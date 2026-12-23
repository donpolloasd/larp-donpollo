//! Host buffers cut from heaps of ours, for the buffers a frame makes and
//! lets go.
//!
//! A committed buffer is an allocation of the graphics kernel's on
//! Microsoft's runtime (`crate::made`): made and freed every frame by the
//! hundred, they keep the card at paging work. A placed buffer is a piece of
//! a heap that stays: making one maps nothing, and letting it go gives its
//! piece back for the next. vkd3d-proton cuts its buffers so by itself.
//!
//! A piece is whole multiples of 64 KiB, the alignment D3D12 places a
//! buffer on; it is given back when the host destroys the buffer, by a
//! private-data object of the buffer's that the host releases then (as
//! `crate::host`'s `Gone`). The layer lets a buffer go only once the
//! submissions that name it have finished (`crate::host::retire`, a list's
//! reset), so a piece is never taken again while the card may use it.
//!
//! What a piece holds when it is taken again is what the buffer before it
//! held: a committed buffer starts zeroed, a placed one does not. So only
//! buffers whose taker writes every byte it reads later are cut here: upload
//! memory the CPU fills, read-back buffers a copy fills, ray tracing's
//! structures, scratch, decoded inputs, instance arrays and compacted sizes
//! (zeroed by their maker), and a list's indirect arguments. Host copies of
//! title memory, which are read where nothing was written, stay committed
//! (the fed graphics heap's is placed over a heap of its own, new and
//! zeroed: `Host::uav_buffer_in_heap`).
//!
//! A piece may also be taken with no buffer in it ([`Tiles`]): the memory
//! that tiles of a reserved buffer are mapped to, ray tracing's structure
//! memory and positions' pool (`crate::sparse`), whose takers write every
//! byte before it is read too.
//!
//! **Heaps go back.** A piece is taken from the fullest heap that has room
//! for it, so that pieces gather in few heaps and the others empty. A heap
//! with every piece free is released, but for one spare of each kind kept
//! empty for the next buffers: made and let go every frame, they would
//! otherwise make and release a heap at the boundary, also while the card's
//! use is past the layer's target, where it stays on a small card. The spare
//! too is released once it has stayed empty for `LARP_HEAP_SPARE_SECS`
//! (5 s; [`second`]), so a kind whose buffers stopped coming holds no heap.
//! A heap's number stays its own while it lives (pieces name it); a released
//! one's number is taken by the next heap made. Releasing is safe once every
//! piece is free: a buffer's piece is given back when the host destroys the
//! buffer, and a [`Tiles`] only once no tile is mapped to it and no
//! submission may use it.
//!
//! **The lock.** `POOLS` protects the table of heaps and their free pieces.
//! The driver call that makes a heap is made with no lock held; the heap is
//! installed under the lock afterwards, its number looked for again there
//! ([`take`]). A heap is released after the lock is let go ([`put_back`]).

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::{GUID, HRESULT, IUnknown, Interface};

/// A heap's size, and the largest buffer cut from one (larger ones are
/// committed, as before). 64 MiB: at 128 a drive on an RX 7700 XT left
/// about 600 MB free in these heaps on the card, each heap kept for the
/// long-lived pieces in it (ray tracing's structures, positions' pool).
const HEAP: u64 = 64 << 20;
const MOST: u64 = 32 << 20;

/// The card's heaps on a tight budget (a card under 10 GB): 32 MiB, the smallest that still
/// holds [`MOST`], so a heap empties and goes back sooner (LarpCity PR #5691, as VODKA v0.7.7
/// `heaps.rs` `SMALL_CARD_HEAP`). `LARP_CARD_HEAP_MB` (32, 64) picks it; read once the card's
/// figures are known, [`HEAP`] before.
fn card_heap_size() -> u64 {
    static SIZE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    if let Some(&s) = SIZE.get() {
        return s;
    }
    match std::env::var("LARP_CARD_HEAP_MB").ok().as_deref().map(str::trim) {
        Some("32") => return *SIZE.get_or_init(|| 32 << 20),
        Some("64") => return *SIZE.get_or_init(|| HEAP),
        _ => {}
    }
    if crate::cardmem::figures().is_none() {
        return HEAP;
    }
    *SIZE.get_or_init(|| if crate::cardmem::tight_budget() { 32 << 20 } else { HEAP })
}

/// A heap's size for `kind`: [`Kind::Zeroed`]'s are smaller
/// (`LARP_ZEROED_HEAP_MB`, 4 to 64, 16 by default). Their pieces are at most
/// [`ZEROED_MOST`] and mostly live long (the host copies of title memory), so
/// one left in a heap keeps the whole heap: the smaller the heaps, the less a
/// few such pieces hold.
fn heap_size(kind: Kind) -> u64 {
    if kind.of_tiles() {
        return tile_heap_size().unwrap_or(HEAP);
    }
    if matches!(kind, Kind::Card | Kind::Brief) {
        return card_heap_size();
    }
    if kind != Kind::Zeroed {
        return HEAP;
    }
    static SIZE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SIZE.get_or_init(|| {
        std::env::var("LARP_ZEROED_HEAP_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|mb| (4..=64).contains(mb))
            .unwrap_or(16)
            << 20
    })
}

/// The size of the heaps apart that [`Tiles`] are cut from, `None` where they lie in the card's
/// heaps with the placed buffers, as before. 4 MiB on a tight budget: in heaps of 32 MiB a few
/// chunks of streamed geometry or of ray tracing's memory, left after a place was driven out of,
/// held the whole heap, up to 1.2 GB of free space on an RX 7600 past its budget.
///
/// `LARP_TILE_HEAP_MB`, or the first word of a file `cajas-tiles.txt` beside the program: 2, 4,
/// 8 or 16, and `0` for `None`. Read once the card's figures are known.
fn tile_heap_size() -> Option<u64> {
    static SIZE: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    if let Some(&size) = SIZE.get() {
        return size;
    }
    crate::cardmem::figures()?;
    *SIZE.get_or_init(|| {
        let file = || {
            let path = std::env::current_exe().ok()?.parent()?.join("cajas-tiles.txt");
            std::fs::read_to_string(path).ok()
        };
        let word = std::env::var("LARP_TILE_HEAP_MB").ok().or_else(file);
        let asked = word
            .as_deref()
            .and_then(|w| w.trim_start_matches('\u{feff}').split_whitespace().next())
            .and_then(|w| w.parse::<u64>().ok())
            .filter(|mb| [0, 2, 4, 8, 16].contains(mb));
        let mb = asked.unwrap_or(if crate::cardmem::tight_budget() { 4 } else { 0 });
        tracing::info!(mb, asked = asked.is_some(), "tiles of reserved buffers: the size of the heaps apart they are cut from (0: the card's heaps)");
        (mb != 0).then_some(mb << 20)
    })
}

/// The empty heaps a kind keeps for its next pieces: one, or [`TILE_SPARES`] of tiles' small
/// ones, so that what comes and goes does not make and release a heap each time; one of them too
/// while the card is short of memory ([`second`] looks).
fn spares(kind: Kind) -> usize {
    if kind.of_tiles() && !SHORT.load(Ordering::Relaxed) { TILE_SPARES } else { 1 }
}
const TILE_SPARES: usize = 8;
static SHORT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Heaps of tiles made since the start, the microseconds their creations took and the longest.
static TILE_HEAPS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// The bytes of `free` that whole windows of `size` cover: what heaps of that size, with the same
/// pieces at the same places, would have empty.
fn whole_windows(free: &BTreeMap<u64, u64>, size: u64) -> u64 {
    free.iter()
        .map(|(&at, &len)| ((at + len) / size * size).saturating_sub(at.next_multiple_of(size)))
        .sum()
}

/// How long a kind's spare heap may stay empty before it is released
/// (`LARP_HEAP_SPARE_SECS`, 30 by default; `0` keeps it, as before).
///
/// 30 s, not the 5 s it was: a 64 MiB heap made and let go again costs the
/// driver a `D3DKMTDestroyAllocation` and the next one a fresh
/// `CreateHeap`, and the title's bursts of placed buffers come and go on the
/// order of tens of seconds. Released on the presenting thread's once-a-second
/// housekeeping, a heap drop is a frame's worth of stall all by itself.
fn spare_secs() -> u64 {
    static SECS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| {
        std::env::var("LARP_HEAP_SPARE_SECS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(30)
    })
}
/// What a buffer is placed on (`D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT`).
const STEP: u64 = 64 << 10;

/// Where a buffer's memory is and how it is reached.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Kind {
    /// The card's memory; shaders may write it.
    Card = 0,
    /// Upload memory, mapped for writing.
    Upload = 1,
    /// Read-back memory.
    ReadBack = 2,
    /// System memory the CPU maps (write-back) and shaders read and write
    /// (`Host::shared_buffer`'s).
    Shared = 3,
    /// The card's memory the CPU can also write (a GPU upload heap, with
    /// resizable BAR): pieces for buffers that must start zeroed
    /// ([`zeroed_buffer`]), cleared through the heap's mapping as they are
    /// taken.
    Zeroed = 4,
    /// The card's memory, as [`Kind::Card`], for buffers that live a
    /// submission or two (ray tracing's scratch, decoded inputs and
    /// instance arrays), in heaps of their own: among the long-lived pieces
    /// (structures, the tiles of reserved buffers) they left holes, and a
    /// heap made for a burst of them kept the long-lived pieces placed in
    /// it meanwhile. `LARP_CARD_SPLIT=0` places them with the others.
    Brief = 5,
    /// The card's memory, for [`Tiles`] of one tile (ray tracing's structure memory), in small
    /// heaps of their own ([`tile_heap_size`]). Apart from the wider ones: a hole of one tile
    /// holds none of those.
    TilesFine = 6,
    /// As [`Kind::TilesFine`], for wider pieces (streamed geometry, positions' pool).
    TilesWide = 7,
}

const KINDS: usize = 8;

impl Kind {
    /// Where its heaps lie, for `crate::hostmem`.
    fn place(self) -> crate::hostmem::Place {
        if matches!(self, Kind::Card | Kind::Zeroed | Kind::Brief | Kind::TilesFine | Kind::TilesWide) {
            crate::hostmem::Place::Card
        } else {
            crate::hostmem::Place::Pc
        }
    }

    /// Whether its heaps hold only [`Tiles`].
    fn of_tiles(self) -> bool {
        matches!(self, Kind::TilesFine | Kind::TilesWide)
    }

    /// The kind whose heaps it is cut from: [`Kind::Brief`] is
    /// [`Kind::Card`] with `LARP_CARD_SPLIT=0`.
    fn heaps(self) -> Kind {
        static SPLIT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if self == Kind::Brief
            && !*SPLIT.get_or_init(|| !std::env::var("LARP_CARD_SPLIT").is_ok_and(|v| v.trim() == "0"))
        {
            return Kind::Card;
        }
        self
    }
}

struct Heap {
    /// [`Kind::Zeroed`]: a buffer over the whole heap, mapped for writing,
    /// that pieces are cleared through; nothing on the card uses it.
    /// Declared before `heap` so Rust drops the placed resource before its
    /// backing `ID3D12Heap`.
    span: Option<(ID3D12Resource, *mut u8)>,
    heap: ID3D12Heap,
    /// Free pieces: offset to length, none touching another.
    free: BTreeMap<u64, u64>,
    /// Their bytes.
    free_bytes: u64,
    /// Its size ([`heap_size`]).
    size: u64,
    /// Since when every piece of it has been free.
    empty_since: Option<std::time::Instant>,
}

impl Heap {
    fn empty(&self) -> bool {
        self.free_bytes == self.size
    }
}

// SAFETY: D3D12 heaps are free-threaded. A released heap has every piece free,
// so nothing writes through `span`'s mapping any more, and dropping it on
// another thread only releases the driver objects.
unsafe impl Send for Heap {}

#[derive(Default)]
struct Pool {
    /// By number; `None`: released, the number free for the next heap made.
    heaps: Vec<Option<Heap>>,
    /// Said once: no more heaps of this kind can be made.
    refused: bool,
    /// Out of memory at the last creation: no heap of this kind is tried
    /// again before this time (`crate::host::now_ms`; 0: none). After
    /// larpcity/larp#4620: a transient out-of-memory no longer turns heaps
    /// of the kind off for the rest of the run.
    cooling_until: u64,
    /// The free bytes of its heaps, and the least they were since the last
    /// [`line`]: what stayed free all that while.
    free: u64,
    low: u64,
}

impl Pool {
    fn less_free(&mut self, len: u64) {
        self.free -= len;
        self.low = self.low.min(self.free);
    }
}
// SAFETY: D3D12 heaps are free-threaded.
unsafe impl Send for Pool {}

/// How long heaps of a kind wait after an out-of-memory creation (larpcity/larp#4620).
const HEAP_RETRY_MS: u64 = 1_000;

static POOLS: Mutex<[Pool; KINDS]> = Mutex::new([const { Pool { heaps: Vec::new(), refused: false, cooling_until: 0, free: 0, low: 0 } }; KINDS]);

/// Buffers placed, buffers given back, pieces lost (a buffer that took no
/// private data), heaps released.
static COUNT: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn pools() -> std::sync::MutexGuard<'static, [Pool; KINDS]> {
    POOLS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A piece of `len` bytes of a heap of `kind`: the heap, its number and the
/// offset. Taken from the fullest heap with a free piece that long (module
/// comment, "Heaps go back"), first fit within it; a heap is made when none
/// has room.
///
/// `POOLS` protects the table only: the heap is made with no lock held, so
/// that a creation (a driver call of 128 MiB) never holds up the buffers the
/// host gives back ([`put_back`]) or another take that finds room. The made
/// heap is then installed under the lock, in a free number looked for again
/// (one may have been released meanwhile), with its first piece cut from it.
/// A heap is in `POOLS` only once installed, so nothing cuts from it or
/// releases it before. Two takes short of room at once make a heap each; one
/// that empties goes by the rule for empty heaps, as any other.
#[track_caller]
fn take(device: &ID3D12Device, kind: Kind, len: u64) -> Option<(ID3D12Heap, usize, u64)> {
    let (heap, number, at, _) = take_mapped(device, kind, len)?;
    Some((heap, number, at))
}

/// As [`take`], with the piece's address in the heap's mapping for a
/// [`Kind::Zeroed`] heap.
#[track_caller]
fn take_mapped(device: &ID3D12Device, kind: Kind, len: u64) -> Option<(ID3D12Heap, usize, u64, Option<*mut u8>)> {
    {
        let mut pools = pools();
        let pool = &mut pools[kind as usize];
        let fullest = pool
            .heaps
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let h = h.as_ref().filter(|h| h.free_bytes >= len)?;
                let (&at, &n) = h.free.iter().find(|&(_, &n)| n >= len)?;
                Some((h.free_bytes, i, at, n))
            })
            .min_by_key(|&(free, ..)| free);
        if let Some((_, i, at, n)) = fullest
            && let Some(h) = pool.heaps[i].as_mut()
        {
            h.free.remove(&at);
            if n > len {
                h.free.insert(at + len, n - len);
            }
            h.free_bytes -= len;
            h.empty_since = None;
            // SAFETY: inside the heap's mapping.
            let data = h.span.as_ref().map(|&(_, d)| unsafe { d.add(at as usize) });
            let heap = h.heap.clone();
            pool.less_free(len);
            return Some((heap, i, at, data));
        }
        if pool.refused || (pool.cooling_until != 0 && crate::host::now_ms() < pool.cooling_until) {
            return None;
        }
    }
    let size = heap_size(kind);
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: size,
        Properties: match kind {
            Kind::Card | Kind::Brief | Kind::TilesFine | Kind::TilesWide => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            Kind::Upload => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() },
            Kind::ReadBack => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() },
            Kind::Shared => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_CUSTOM,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
                MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
                ..Default::default()
            },
            Kind::Zeroed => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_GPU_UPLOAD, ..Default::default() },
        },
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    let started = std::time::Instant::now();
    // SAFETY: plain creation.
    let made = { let _vt = crate::vramtrace::scope(crate::vramtrace::Site::Heap); unsafe { device.CreateHeap(&desc, &mut heap) } };
    let Some(heap) = made.as_ref().ok().and(heap) else {
        let error = made.err().map(|e| e.code());
        let mut pools = pools();
        let pool = &mut pools[kind as usize];
        if error == Some(windows::core::HRESULT(crate::object::E_OUTOFMEMORY)) && !pool.refused {
            // larpcity/larp#4620: out of memory is often brief near the card's
            // budget; wait a second, then try one heap again.
            if pool.cooling_until == 0 {
                tracing::warn!(
                    kind = kind as usize,
                    "out of memory making a heap for placed buffers: heaps of this kind paused for 1 s, then tried again"
                );
            }
            pool.cooling_until = crate::host::now_ms() + HEAP_RETRY_MS;
        } else if !pool.refused {
            pool.refused = true;
            tracing::warn!(kind = kind as usize, ?error, "no heap for placed buffers: buffers of this kind are committed from now on");
        }
        return None;
    };
    if kind.of_tiles() {
        let us = started.elapsed().as_micros() as u64;
        TILE_HEAPS[0].fetch_add(1, Ordering::Relaxed);
        TILE_HEAPS[1].fetch_add(us, Ordering::Relaxed);
        TILE_HEAPS[2].fetch_max(us, Ordering::Relaxed);
    }
    crate::made::at("heap of placed buffers", size);
    crate::hostmem::heap_of_pieces(kind.place(), size);
    if kind.place() == crate::hostmem::Place::Card {
        crate::vramtrace::counted(size);
        // Placed buffers have no priority of their own: the heap carries it (Jaxe, vodka-rdna).
        crate::residency::critical_heap(&heap);
    }
    crate::host::name(&heap, || "a heap of placed buffers".into());
    let span = if kind == Kind::Zeroed {
        let Some(span) = span_of(device, &heap, size) else {
            let mut pools = pools();
            let pool = &mut pools[kind as usize];
            if !pool.refused {
                pool.refused = true;
                tracing::warn!("zeroed placed buffers: a heap could not be mapped: committed from now on");
            }
            drop(pools);
            crate::hostmem::heap_of_pieces_gone(kind.place(), size);
            return None;
        };
        Some(span)
    } else {
        None
    };
    let data = span.as_ref().map(|&(_, d)| d);
    let mut free = BTreeMap::new();
    if size > len {
        free.insert(len, size - len);
    }
    let made = Heap { heap: heap.clone(), span, free, free_bytes: size - len, size, empty_since: None };
    let mut pools = pools();
    let pool = &mut pools[kind as usize];
    if pool.cooling_until != 0 {
        pool.cooling_until = 0;
        tracing::info!(kind = kind as usize, "heaps for placed buffers are made again");
    }
    pool.free += size - len;
    let number = match pool.heaps.iter().position(Option::is_none) {
        Some(i) => {
            pool.heaps[i] = Some(made);
            i
        }
        None => {
            pool.heaps.push(Some(made));
            pool.heaps.len() - 1
        }
    };
    Some((heap, number, 0, data))
}

/// A buffer over the whole of `heap` (a GPU upload heap), mapped for
/// writing: what [`Kind::Zeroed`] pieces are cleared through.
fn span_of(device: &ID3D12Device, heap: &ID3D12Heap, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    let mut data = std::ptr::null_mut();
    // SAFETY: a heap of ours; the buffer is only mapped, never used on the card.
    unsafe {
        device.CreatePlacedResource(heap, 0, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made).ok()?;
        let span = made?;
        // An empty read range: the CPU only writes through it.
        span.Map(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }), Some(&mut data)).ok()?;
        (!data.is_null()).then_some((span, data.cast()))
    }
}

/// Gives a placed buffer's piece back ([`put_back`]), counted.
fn give(kind: usize, heap: usize, at: u64, len: u64) {
    put_back(kind, heap, at, len);
    COUNT[1].fetch_add(1, Ordering::Relaxed);
}

/// A piece free again: joined with the free pieces beside it. A heap it
/// leaves empty is released unless it is its kind's spare (module comment,
/// "Heaps go back").
fn put_back(kind: usize, heap: usize, mut at: u64, mut len: u64) {
    // The piece's own bytes: `len` grows by the free pieces it joins.
    let given = len;
    let released = {
        let mut pools = pools();
        let pool = &mut pools[kind];
        let Some(Some(h)) = pool.heaps.get_mut(heap) else { return };
        h.free_bytes += len;
        if h.empty() {
            h.empty_since = Some(std::time::Instant::now());
        }
        if let Some((&before, &n)) = h.free.range(..at).next_back()
            && before + n == at
        {
            h.free.remove(&before);
            at = before;
            len += n;
        }
        if let Some(&n) = h.free.get(&(at + len)) {
            h.free.remove(&(at + len));
            len += n;
        }
        h.free.insert(at, len);
        pool.free += given;
        let others_empty = || pool.heaps.iter().enumerate().filter(|(i, h)| *i != heap && h.as_ref().is_some_and(Heap::empty)).count();
        if pool.heaps[heap].as_ref().is_some_and(Heap::empty) && others_empty() >= spares(KIND_OF[kind]) {
            let h = pool.heaps[heap].take();
            if let Some(h) = &h {
                pool.less_free(h.size);
            }
            h
        } else {
            None
        }
    };
    if let Some(h) = released {
        release(kind, h);
    }
}

/// Releases a heap taken out of its pool, with no lock held: the host's
/// release of the heap.
///
/// Handed to `larp-reaper` rather than dropped here: this runs on whichever
/// thread gave the last piece back — in `second`, the thread that presents —
/// and dropping a 64 MiB `ID3D12Heap` there is a `D3DKMTDestroyAllocation`
/// that stalls the frame it lands in.
fn release(kind: usize, h: Heap) {
    crate::hostmem::heap_of_pieces_gone(KIND_OF[kind].place(), h.size);
    COUNT[3].fetch_add(1, Ordering::Relaxed);
    // No byte weight: the reaper's budget is the PC's memory of the buffers it
    // holds, and a heap is a driver object, not RAM.
    crate::host::reap_now(0, h);
}

/// Once a second: releases each kind's spare heap that has stayed empty for
/// [`spare_secs`] (module comment, "Heaps go back").
pub(crate) fn second() {
    let mut secs = spare_secs();
    if secs == 0 {
        return;
    }
    let short = crate::cardmem::release_fast();
    SHORT.store(short, Ordering::Relaxed);
    if short {
        secs = 1;
    }
    let mut released = Vec::new();
    {
        let mut pools = pools();
        for (kind, pool) in pools.iter_mut().enumerate() {
            for i in 0..pool.heaps.len() {
                let old = pool.heaps[i]
                    .as_ref()
                    .is_some_and(|h| h.empty() && h.empty_since.is_some_and(|t| t.elapsed().as_secs() >= secs));
                if old && let Some(h) = pool.heaps[i].take() {
                    pool.less_free(h.size);
                    released.push((kind, h));
                }
            }
        }
    }
    for (kind, h) in released {
        release(kind, h);
    }
}

/// Releases every empty heap of the card's own memory ([`Kind::Card`], [`Kind::Brief`], tiles') now, the
/// spare of each kind too, and returns their bytes: for a card past its budget that stays there
/// (`crate::cardmem` `pressure_trim`). A kind asking again makes a heap, as after a spare's idle
/// seconds.
pub(crate) fn trim_empty() -> u64 {
    let mut released = Vec::new();
    {
        let mut pools = pools();
        for kind in [Kind::Card, Kind::Brief, Kind::TilesFine, Kind::TilesWide].map(|k| k as usize) {
            let pool = &mut pools[kind];
            for i in 0..pool.heaps.len() {
                if pool.heaps[i].as_ref().is_some_and(Heap::empty)
                    && let Some(h) = pool.heaps[i].take()
                {
                    pool.less_free(h.size);
                    released.push((kind, h));
                }
            }
        }
    }
    let bytes = released.iter().map(|(_, h)| h.size).sum();
    for (kind, h) in released {
        release(kind, h);
    }
    bytes
}

/// For the memory line (`crate::hostmem`, `LARP_MEM_LINE`): by kind with
/// heaps, how many and their size, their free bytes, the least they were
/// since the last line, the empty heaps, the largest free piece and the
/// count of free pieces. Starts the next span of the least free.
pub(crate) fn line() -> String {
    const NAMES: [&str; KINDS] = ["card", "upload", "read-back", "shared", "zeroed", "card, brief", "card, tiles of 64 KB", "card, wider tiles"];
    let mb = |b: u64| b >> 20;
    let mut pools = pools();
    let mut parts = Vec::new();
    for (kind, pool) in pools.iter_mut().enumerate() {
        let heaps: Vec<&Heap> = pool.heaps.iter().flatten().collect();
        if !heaps.is_empty() {
            let empty = heaps.iter().filter(|h| h.empty()).count();
            let largest = heaps.iter().flat_map(|h| h.free.values()).max().copied().unwrap_or(0);
            let holes: usize = heaps.iter().map(|h| h.free.len()).sum();
            let full = heaps.iter().filter(|h| h.free_bytes * 4 < h.size).count();
            parts.push(format!(
                "{} {} of {} MB, free {} (at least {} all the while), {empty} empty, {full} over 3/4 taken, largest free \
                 piece {} KiB, {holes} free pieces",
                NAMES[kind],
                heaps.len(),
                mb(heap_size(KIND_OF[kind])),
                mb(pool.free),
                mb(pool.low),
                largest >> 10,
            ));
        }
        // What smaller heaps would have empty, with the pieces where they are.
        let of_card = KIND_OF[kind].place() == crate::hostmem::Place::Card;
        if of_card && let Some(part) = parts.last_mut().filter(|_| !heaps.is_empty()) {
            let size = heap_size(KIND_OF[kind]);
            for small in [2u64, 4, 8].into_iter().filter(|m| (m << 20) < size) {
                let bytes: u64 = heaps.iter().map(|h| whole_windows(&h.free, small << 20)).sum();
                part.push_str(&format!(", {} would be empty in heaps of {small} MB", mb(bytes)));
            }
        }
        pool.low = pool.free;
    }
    let [made, us, longest] = [0, 1, 2].map(|i| TILE_HEAPS[i].load(Ordering::Relaxed));
    if made != 0 {
        parts.push(format!("heaps of tiles made since the start {made}, {} ms in all, the longest {:.1} ms", us / 1000, longest as f64 / 1000.0));
    }
    parts.join("; ")
}

const KIND_OF: [Kind; KINDS] = [Kind::Card, Kind::Upload, Kind::ReadBack, Kind::Shared, Kind::Zeroed, Kind::Brief, Kind::TilesFine, Kind::TilesWide];

/// The piece a placed buffer lies in, given back when the host destroys the
/// buffer: private data of the buffer, a minimal COM object (its first
/// field the table of `IUnknown`'s three methods). Its bytes are counted in
/// `pool` (`crate::hostmem`) while it is taken.
#[repr(C)]
struct Piece {
    methods: &'static Methods,
    refs: AtomicU32,
    pool: crate::hostmem::Pool,
    kind: Kind,
    heap: usize,
    at: u64,
    len: u64,
}

#[repr(C)]
struct Methods {
    query: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

static METHODS: Methods = Methods { query: Piece::query, add_ref: Piece::add_ref, release: Piece::release };

/// The key of a [`Piece`] in a buffer's private data.
const KEY: GUID = GUID::from_u128(0x8f3a_2c51_6d0b_4e7a_9c14_5b2e_71d8_a6f3);

impl Piece {
    unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
        if out.is_null() {
            return windows::Win32::Foundation::E_POINTER;
        }
        // SAFETY: the caller's pointers; `this` is a live `Piece`.
        unsafe {
            if !iid.is_null() && *iid == IUnknown::IID {
                Piece::add_ref(this);
                *out = this;
                return windows::Win32::Foundation::S_OK;
            }
            *out = std::ptr::null_mut();
        }
        windows::Win32::Foundation::E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        // SAFETY: a live `Piece`.
        unsafe { &*this.cast::<Piece>() }.refs.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        // SAFETY: a live `Piece`.
        let left = unsafe { &*this.cast::<Piece>() }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            // SAFETY: the last reference: made by `Box::into_raw` in `buffer`.
            let piece = unsafe { Box::from_raw(this.cast::<Piece>()) };
            crate::hostmem::piece_back(piece.pool, piece.kind.place(), piece.len);
            give(piece.kind as usize, piece.heap, piece.at, piece.len);
        }
        left
    }
}

/// A buffer of `size` bytes of `kind` for `pool`, placed in a heap of ours,
/// starting in `state` with `flags`; `None` where it is too large for one
/// or no heap can be made (the caller makes a committed one, as before).
/// Its bytes are not zeroed.
#[track_caller]
pub(crate) fn buffer(
    device: &ID3D12Device,
    kind: Kind,
    pool: crate::hostmem::Pool,
    size: u64,
    state: D3D12_RESOURCE_STATES,
    flags: D3D12_RESOURCE_FLAGS,
) -> Option<ID3D12Resource> {
    let len = size.max(1).next_multiple_of(STEP);
    if len > MOST {
        return None;
    }
    let kind = kind.heaps();
    let (heap, number, at) = take(device, kind, len)?;
    place_in(device, kind, pool, size, len, heap, number, at, state, flags)
}

/// Places a buffer of `size` in the piece `at`, `len` long, of heap `number`
/// of `kind`, with its [`Piece`]; the piece is given back where it cannot be.
#[allow(clippy::too_many_arguments)]
fn place_in(
    device: &ID3D12Device,
    kind: Kind,
    pool: crate::hostmem::Pool,
    size: u64,
    len: u64,
    heap: ID3D12Heap,
    number: usize,
    at: u64,
    state: D3D12_RESOURCE_STATES,
    flags: D3D12_RESOURCE_FLAGS,
) -> Option<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size.max(1),
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a heap of ours and a piece of it nothing else lies in.
    let placed = unsafe { device.CreatePlacedResource(&heap, at, &desc, state, None, &mut made) };
    let Some(buffer) = placed.as_ref().ok().and(made) else {
        give(kind as usize, number, at, len);
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::warn!(
                error = ?placed.err(),
                size,
                kind = kind as usize,
                "a buffer could not be placed in a heap of ours: committed instead (said once)"
            );
        });
        return None;
    };
    let piece = Box::into_raw(Box::new(Piece {
        methods: &METHODS,
        refs: AtomicU32::new(1),
        pool,
        kind,
        heap: number,
        at,
        len,
    }));
    // SAFETY: a COM object of ours, its first field its method table; the
    // `IUnknown` made here owns the reference it was made with.
    let unknown = unsafe { IUnknown::from_raw(piece.cast()) };
    // SAFETY: a plain call on a live buffer; the host takes a reference of
    // its own, and releases it when it destroys the buffer.
    if unsafe { buffer.SetPrivateDataInterface(&KEY, &unknown) }.is_err() {
        // The piece is given back when `unknown` goes, right here: keep it
        // out of the heap instead, so that nothing else is placed in it
        // while this buffer lives.
        std::mem::forget(unknown);
        COUNT[2].fetch_add(1, Ordering::Relaxed);
    }
    // Counted while taken; a lost piece stays counted, as it stays taken.
    crate::hostmem::piece(pool, kind.place(), len);
    COUNT[0].fetch_add(1, Ordering::Relaxed);
    Some(buffer)
}

/// The sizes [`zeroed_buffer`] takes: on an RX 7700 XT the driver gives a
/// committed buffer of over 60 and up to 256 KiB 256 KiB of the card's
/// memory, and one up to 512 KiB 512 (`crate::vramtrace`'s test); placed,
/// it takes its size on 64 KiB. Larger ones cost their size committed.
const ZEROED_MOST: u64 = 512 << 10;

/// A buffer of `size` bytes in the card's memory for `pool`, unordered
/// access, starting in the common state and zeroed as a committed one is:
/// placed in a [`Kind::Zeroed`] heap, its piece cleared through the heap's
/// mapping before it is placed. `None` outside [`ZEROED_MOST`], where the
/// host has no GPU upload heaps or none can be made (the caller makes a
/// committed one). Its piece was a buffer's that the host destroyed, so no
/// submission uses it; a later one sees the cleared bytes
/// (`ExecuteCommandLists` orders what the CPU wrote before it).
#[track_caller]
pub(crate) fn zeroed_buffer(device: &ID3D12Device, pool: crate::hostmem::Pool, size: u64) -> Option<ID3D12Resource> {
    let len = size.max(1).next_multiple_of(STEP);
    if len > ZEROED_MOST || crate::residency::of_pool(pool).is_some() || !zeroed_on(device) {
        return None;
    }
    let (heap, number, at, data) = take_mapped(device, Kind::Zeroed, len)?;
    let Some(data) = data else {
        give(Kind::Zeroed as usize, number, at, len);
        return None;
    };
    // SAFETY: the piece's bytes in the heap's mapping, ours alone now.
    unsafe { std::ptr::write_bytes(data, 0, len as usize) };
    // The write-combined stores done before the buffer is handed out.
    std::sync::atomic::fence(Ordering::SeqCst);
    place_in(device, Kind::Zeroed, pool, size, len, heap, number, at, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
}

/// Whether [`zeroed_buffer`] places: the host has GPU upload heaps, and
/// `LARP_ZEROED_HEAPS` is not `0`.
fn zeroed_on(device: &ID3D12Device) -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        if std::env::var("LARP_ZEROED_HEAPS").is_ok_and(|v| v.trim() == "0") {
            return false;
        }
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS16::default();
        // SAFETY: a plain query into a struct of its size.
        let asked = unsafe {
            device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS16, (&raw mut options).cast(), size_of_val(&options) as u32)
        };
        let on = asked.is_ok() && options.GPUUploadHeapSupported.as_bool();
        tracing::info!(on, "zeroed placed buffers (LARP_ZEROED_HEAPS): buffers of 64 to 512 KiB that start zeroed are placed in GPU upload heaps");
        on
    })
}

/// A piece of a heap of ours with no buffer placed in it: memory that tiles of a reserved
/// resource are mapped to (`crate::sparse`). Counted in its pool (`crate::hostmem`) while it is
/// held, and given back when it is dropped: its holder drops it only once no tile is mapped to
/// it and no submission that may use it is running, so a piece is never another buffer's while
/// the card may reach it through a mapping.
/// A piece that was one buffer's is another's only in a later submission: D3D12 needs no
/// aliasing barrier there ("the synchronization definition of ExecuteCommandLists is equivalent
/// to an aliasing barrier", `CreatePlacedResource`), and a buffer needs no initialization.
pub(crate) struct Tiles {
    heap: ID3D12Heap,
    number: usize,
    at: u64,
    len: u64,
    kind: Kind,
    pool: crate::hostmem::Pool,
}

// SAFETY: D3D12 heaps are free-threaded.
unsafe impl Send for Tiles {}
// SAFETY: as above.
unsafe impl Sync for Tiles {}

impl Tiles {
    /// The heap it lies in.
    pub(crate) fn heap(&self) -> &ID3D12Heap {
        &self.heap
    }

    /// Its offset in the heap, in bytes (on 64 KiB, a tile's size).
    pub(crate) fn at(&self) -> u64 {
        self.at
    }
}

impl Drop for Tiles {
    fn drop(&mut self) {
        crate::hostmem::piece_back(self.pool, self.kind.place(), self.len);
        put_back(self.kind as usize, self.number, self.at, self.len);
    }
}

/// A piece of `len` bytes (whole 64 KiB tiles, at most the largest piece a buffer is cut from)
/// of a heap of `kind` for `pool`, with no buffer in it; `None` where it is larger or no heap
/// has room and none can be made.
pub(crate) fn tiles(device: &ID3D12Device, kind: Kind, pool: crate::hostmem::Pool, len: u64) -> Option<Tiles> {
    if len == 0 || !len.is_multiple_of(STEP) || len > MOST {
        return None;
    }
    let kind = match tile_heap_size() {
        Some(size) if kind == Kind::Card && len <= size => {
            if len == STEP { Kind::TilesFine } else { Kind::TilesWide }
        }
        _ => kind,
    };
    // Where no heap of tiles can be made (the card is out of memory), the large heaps may still
    // have a piece free: a tile not mapped is a missing model, one in a large heap is not.
    let (kind, (heap, number, at)) = match take(device, kind, len) {
        Some(piece) => (kind, piece),
        None if kind.of_tiles() => (Kind::Card, take(device, Kind::Card, len)?),
        None => return None,
    };
    crate::hostmem::piece(pool, kind.place(), len);
    Some(Tiles { heap, number, at, len, kind, pool })
}

/// For the line of `crate::made`: buffers placed and given back since the
/// start, pieces lost, heaps held, heaps released since the start.
pub(crate) fn counts() -> [u64; 5] {
    let heaps = pools().iter().map(|p| p.heaps.iter().flatten().count() as u64).sum();
    [
        COUNT[0].load(Ordering::Relaxed),
        COUNT[1].load(Ordering::Relaxed),
        COUNT[2].load(Ordering::Relaxed),
        heaps,
        COUNT[3].load(Ordering::Relaxed),
    ]
}
