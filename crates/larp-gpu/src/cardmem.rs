//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), and the
//!   streaming pressure ([`Pressure`]) thins far textures first while the
//!   pool refuses or the card is past its target, which the title then
//!   streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

pub(crate) mod placeline;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::RayReconstruction
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a thirty-second
    /// of it, at least [`MARGIN_LEAST`].
    /// (LarpCity PR #5691.)
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 32).max(MARGIN_LEAST))
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }

    /// The card's use is past its budget: the system then moves allocations of the process to
    /// the PC's memory.
    pub(crate) fn over_budget(&self) -> bool {
        self.budget != 0 && self.used > self.budget
    }
}

/// The least margin between the budget and the target. (A sixteenth of the
/// budget, at least 256 MB, held a 6 GB card at 4.7-4.8 GB of a budget of
/// 5226 MB that never moved, with streamed textures thinned for want of
/// room.)
/// (LarpCity PR #5691.)
const MARGIN_LEAST: u64 = 160 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
    placed: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0, placed: 0 });

/// The figures of this frame and the streamed textures' heaps' bytes at the
/// look that gave them; the system is asked at the first call of a frame
/// (and after [`HELD`] where none begins). `None`: the system reports none.
fn look() -> (Option<Figures>, u64) {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    let (figures, heaps) = (l.figures, l.heaps);
    drop(l);
    crate::texheap::keep_empty(spare_bytes(figures, crate::texheap::empty_bytes()));
    (figures, heaps)
}

/// The most bytes of empty texture heaps the pools keep together, however much room the card
/// has (larpcity/larp#4256).
pub(crate) const SPARE_MOST: u64 = 1 << 30;
/// How many heaps the pools keep empty however tight the card is: the two emptied last.
const SPARE_HEAPS: u64 = 2;

/// The bytes of empty heaps the texture pools keep together: half of what the use other than the
/// `kept` empty heaps leaves under the target, between two heaps and [`SPARE_MOST`]. A late read
/// of a freed texture then lands in memory still mapped (larpcity/larp#4256).
pub(crate) fn spare_bytes(figures: Option<Figures>, kept: u64) -> u64 {
    spare_bytes_for(figures, kept, crate::texheap::block())
}

fn spare_bytes_for(figures: Option<Figures>, kept: u64, block: u64) -> u64 {
    let room = figures.map_or(0, |f| f.target().saturating_sub(f.used.saturating_sub(kept)));
    (room / 2).clamp(SPARE_HEAPS * block, SPARE_MOST)
}

fn refresh_look(l: &mut Look) {
    let frame = crate::frame::current();
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return;
    }
    let asked = ASKED.load(Relaxed);
    l.figures = crate::host::host().and_then(|h| h.video_memory()).map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    });
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    l.placed = 0;
    (l.frame, l.at) = (frame, Some(Instant::now()));
    add(LOOKS, 1);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
/// Whether empty heaps and idle tiles are let go at once: on a tight budget, while the card's
/// use is past its target (after vodka-rdna `heaps.rs`, empty heaps released within a second
/// past the system's budget, and VODKA v0.7.7 `heaps.rs`/`sparse.rs`). Without pressure they
/// wait as before. `LARP_FAST_RELEASE=0`: never.
pub(crate) fn release_fast() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    recovering()
        || (*ON.get_or_init(|| !std::env::var("LARP_FAST_RELEASE").is_ok_and(|v| v.trim() == "0"))
            && tight_budget()
            && figures().is_some_and(|f| f.used >= f.target()))
}

pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`Pressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// (LarpCity PR #5691.)
pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    texture_drop().max(adaptive_drop(PRESSURE_LEVEL.load(Relaxed) as u32, band))
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// the farthest bands first, the nearest last, so what is in front of the
/// camera keeps its detail longest.
///
/// | level | bands 0-1 (far) | band 2 | band 3 (near) |
/// |-------|-----------------|--------|---------------|
/// | 0     | 0               | 0      | 0             |
/// | 1     | 1               | 0      | 0             |
/// | 2     | 1               | 1      | 0             |
/// | 3     | 2               | 1      | 1             |
/// | 4     | 2               | 2      | 2             |
/// (LarpCity PR #5691.)
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    let far = band <= 1;
    match level {
        0 => 0,
        1 => u32::from(far),
        2 => u32::from(band <= 2),
        3 => 1 + u32::from(far),
        4 => MOST_TEXTURE_DROP,
        // Level 5 (cards of 8 GB or less, [`pressure_extra`]): one more level below the title's
        // choice. Bands 0 to 2 are already at the coarsest at level 4, so only the nearest band
        // (3) is asked for less; `stream_band` never goes under band 0.
        _ => MOST_TEXTURE_DROP + 1,
    }
}

/// The streaming pressure: how far the streamed textures are thinned below
/// the title's choice, by distance ([`adaptive_drop`]), so the title's
/// streamed pool and the card hold what is near and needed now.
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals at the pool's budget or the card's use past its target;
/// down one after a calm of [`LOWER_FRAMES`] frames (no refusals, the pool
/// under nine tenths of its budget, the card under its target), the calm
/// asked for doubling each time a lowering is undone soon after
/// ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A card with room
/// stays at level 0: nothing changes there.
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
}

/// One frame's figures for [`Pressure::step`].
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Hand-outs refused at the pool's budget or for room since the last step.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// The card's use is past the layer's target.
    pub(crate) card_over: bool,
    /// The card's use is past the budget itself (nuestra, after vodka-rdna's `card_over_budget`): the
    /// pressure climbs to the top there, not only to [`CARD_OVER_MOST`].
    pub(crate) card_past_budget: bool,
    /// The card is one of 8 GB or less and the pressure may go one level past
    /// [`MOST_PRESSURE`] ([`pressure_extra`]).
    pub(crate) extra: bool,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target raises the pressure to (far and middle
/// bands thinned, the nearest whole).
const CARD_OVER_MOST: u32 = 2;
/// The extra level the pressure takes on a card of 8 GB or less ([`pressure_extra`]).
pub(crate) const EXTRA_PRESSURE: u32 = MOST_PRESSURE + 1;
/// Frames the card must stay past its budget at [`MOST_PRESSURE`] before the extra level (about
/// 30 s at 30 fps): the top level had held an RX 6600 0.8 GB over its budget for 45 minutes.
const EXTRA_FRAMES: u32 = 900;
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 450;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;

impl Default for Pressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl Pressure {
    /// At level 0, with no lowering behind it.
    const NEW: Pressure = Pressure { level: 0, hot: 0, calm: 0, bounces: 0, since_lower: u32::MAX };

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // The card past its target raises only to CARD_OVER_MOST and holds
        // there: much of its use is no streamed texture's (the runtime's,
        // the title's targets and geometry), and thinning the near ones for
        // it would leave them blurred for good. Refusals raise to the top.
        let card_pressed = (s.card_over && self.level < CARD_OVER_MOST) || s.card_past_budget;
        let pressed = s.refused > 0 || card_pressed;
        if pressed {
            self.calm = 0;
            // Past the top level only the card past its budget goes on, and for long enough.
            if self.level >= MOST_PRESSURE && !(s.extra && s.card_past_budget) {
                self.hot = 0;
                return None;
            }
            self.hot += 1;
            let (most, frames) = if self.level >= MOST_PRESSURE { (EXTRA_PRESSURE, EXTRA_FRAMES) } else { (MOST_PRESSURE, RAISE_FRAMES) };
            if self.hot >= frames && self.level < most {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                return Some(self.level);
            }
            return None;
        }
        self.hot = 0;
        if s.pool_milli >= 900 || (s.card_over && self.level <= CARD_OVER_MOST) || s.card_past_budget {
            // Full but taking what it asks: hold.
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// [`Pressure::level`], read at every band.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// Post-spill recovery (after tequila `fe6452c`, "post-spill VRAM recovery for 8 GB cards"; the
/// same trap in an RX 6600 of 8 GB: its use went 1255 MB past the budget, the system moved
/// allocations to the PC's memory, and the card stayed at the target for the next hour with
/// what had moved never coming back: 30 fps down to 11).
///
/// What the system moved comes back only when there is room for it under the budget. So after a
/// sample past the budget the layer keeps giving memory back until the use is under
/// [`Recovery::floor`] (the target less the reserve) for [`RECOVER_CALM`] frames, or until
/// [`RECOVER_MOST`] frames pass with no sample past the budget. While it lasts
/// ([`recovering`]): idle sparse chunks unmap after 0.5 s (`crate::sparse`), empty card heaps
/// and idle scratch go every second ([`release_fast`], [`recovery_trim`]), compaction of
/// texture heaps takes two blocks of slack (`crate::texheap`) and the elastic pool budget aims
/// at the floor. `LARP_SPILL_RECOVERY=0`: never.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Recovery {
    /// Frames left before it ends without reaching the floor (0: not recovering).
    left: u32,
    /// Consecutive frames at or under the floor.
    calm: u32,
    /// Frames since it began.
    frames: u32,
    /// Why the last one ended (`None` before the first).
    last: Option<EndReason>,
}

/// Why a [`Recovery`] ended: the use stayed under the floor for [`RECOVER_CALM`] frames, or
/// [`RECOVER_MOST`] frames passed with no sample past the budget with the floor never reached
/// (the working set lies between the floor and the budget, where trimming caches cannot go).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EndReason {
    Floor,
    Timeout,
}

/// Frames at or under the floor that end a recovery (2 to 4 s at 30 to 60 fps).
const RECOVER_CALM: u32 = 120;
/// Frames after the last sample past the budget that end a recovery whose floor is not reached.
const RECOVER_MOST: u32 = 2400;
/// Frames between two trims while recovering (2 s at 30 fps).
const RECOVER_TRIM_EVERY: u64 = 60;

impl Recovery {
    pub(crate) const NEW: Recovery = Recovery { left: 0, calm: 0, frames: 0, last: None };

    /// Where a recovery aims the use: the target less the streamed textures' reserve, the room
    /// the system needs to bring back what it moved.
    pub(crate) fn floor(f: Figures) -> u64 {
        f.target().saturating_sub(f.reserve())
    }

    pub(crate) fn active(&self) -> bool {
        self.left != 0
    }

    /// Steps by one frame's figures: `Some(true)` on entering, `Some(false)` on leaving.
    pub(crate) fn step(&mut self, card: Option<Figures>) -> Option<bool> {
        let f = card.filter(|f| f.budget != 0)?;
        if f.over_budget() {
            let entered = !self.active();
            *self = Recovery { left: RECOVER_MOST, calm: 0, frames: if entered { 0 } else { self.frames }, last: self.last };
            return entered.then_some(true);
        }
        if !self.active() {
            return None;
        }
        self.calm = if f.used <= Self::floor(f) { self.calm + 1 } else { 0 };
        self.left -= 1;
        self.frames = self.frames.saturating_add(1);
        if self.calm >= RECOVER_CALM || self.left == 0 {
            let reason = if self.calm >= RECOVER_CALM { EndReason::Floor } else { EndReason::Timeout };
            *self = Recovery { last: Some(reason), frames: self.frames, ..Recovery::NEW };
            return Some(false);
        }
        None
    }
}

/// [`Recovery::active`], read without a lock by the pools.
static RECOVERING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RECOVERIES: AtomicU64 = AtomicU64::new(0);
/// What this recovery let go of so far, in bytes, and the least the card's use was in it.
static RECOVERY_SCRATCH: AtomicU64 = AtomicU64::new(0);
static RECOVERY_HEAPS: AtomicU64 = AtomicU64::new(0);
static RECOVERY_LEAST: AtomicU64 = AtomicU64::new(u64::MAX);
static RECOVERY: Mutex<Recovery> = Mutex::new(Recovery::NEW);

/// Whether the card is recovering from a spill past its budget ([`Recovery`]): one relaxed load.
pub(crate) fn recovering() -> bool {
    RECOVERING.load(Relaxed)
}

fn spill_recovery_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_SPILL_RECOVERY").is_ok_and(|v| v.trim() == "0"))
}

/// Steps the recovery for this frame and, while it lasts, lets go of idle scratch chunks and
/// empty card heaps every [`RECOVER_TRIM_EVERY`] frames.
fn recovery_tick(frame: u64) {
    if !spill_recovery_on() {
        return;
    }
    let Ok(mut r) = RECOVERY.try_lock() else { return };
    let card = figures();
    match r.step(card) {
        Some(true) => {
            RECOVERIES.fetch_add(1, Relaxed);
            RECOVERING.store(true, Relaxed);
            RECOVERY_SCRATCH.store(0, Relaxed);
            RECOVERY_HEAPS.store(0, Relaxed);
            RECOVERY_LEAST.store(u64::MAX, Relaxed);
            if let Some(f) = card {
                tracing::info!(
                    frame,
                    card_mb = f.used >> 20,
                    budget_mb = f.budget >> 20,
                    floor_mb = Recovery::floor(f) >> 20,
                    "card memory: past the budget, the system moves allocations to the PC's memory; recovering until \
                     the use stays under the floor (LARP_SPILL_RECOVERY=0 turns it off)"
                );
            }
        }
        Some(false) => {
            RECOVERING.store(false, Relaxed);
            let least = RECOVERY_LEAST.load(Relaxed);
            tracing::info!(
                frame,
                reason = match r.last {
                    Some(EndReason::Floor) => "floor: the use stayed under it",
                    Some(EndReason::Timeout) => "timeout: no sample past the budget, the floor was not reached",
                    None => "unknown",
                },
                frames = r.frames,
                card_mb = card.map_or(0, |f| f.used >> 20),
                floor_mb = card.map_or(0, |f| Recovery::floor(f) >> 20),
                least_card_mb = if least == u64::MAX { 0 } else { least >> 20 },
                scratch_let_go_mb = RECOVERY_SCRATCH.load(Relaxed) >> 20,
                heaps_let_go_mb = RECOVERY_HEAPS.load(Relaxed) >> 20,
                "card memory: recovery from the spill ended"
            );
        }
        None => {}
    }
    let active = r.active();
    drop(r);
    if active && let Some(f) = card {
        RECOVERY_LEAST.fetch_min(f.used, Relaxed);
    }
    if active && frame % RECOVER_TRIM_EVERY == 0 {
        let scratch = crate::host::trim_spare_chunks();
        let heaps = crate::heaps::trim_empty();
        RECOVERY_SCRATCH.fetch_add(scratch, Relaxed);
        RECOVERY_HEAPS.fetch_add(heaps, Relaxed);
        if scratch + heaps != 0 {
            tracing::info!(
                frame,
                scratch_mb = scratch >> 20,
                heaps_mb = heaps >> 20,
                "card memory: recovering from a spill: idle scratch chunks and empty card heaps let go"
            );
        }
    }
}

/// Frames between two passes of [`demote_tick`] (1 s at 30 fps) and the most each sends back.
const DEMOTE_EVERY: u64 = 30;
const DEMOTE_MOST: u64 = 128 << 20;
/// Idle time before a copy in the card is cold (LNX-xsp's 5 s).
const DEMOTE_IDLE_MS: u64 = 5_000;
static DEMOTED: AtomicU64 = AtomicU64::new(0);

/// With the card past its target, sends cold host copies of title buffers back to the PC's
/// memory ([`crate::shadow::demote_cold`]): the layer chooses what leaves the card (what nothing
/// has read for seconds) instead of the system choosing past the budget. The title's image is
/// the same. `LARP_CARD_DEMOTE=0`: never.
fn demote_tick(frame: u64, card_over: bool) {
    if !card_over || frame % DEMOTE_EVERY != 0 || !crate::shadow::demote_on() {
        return;
    }
    // The copies take PC memory: only while the PC has plenty beyond them (a machine of 16 GB
    // has little to spare; the game's own 11 GB resident came out of it). `LARP_CARD_DEMOTE_RAM_MB`
    // is the free RAM kept after a pass, 4096 by default.
    static KEEP: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let keep = *KEEP.get_or_init(|| {
        std::env::var("LARP_CARD_DEMOTE_RAM_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(4096) << 20
    });
    let Some(free) = crate::host::available_physical_ram() else { return };
    let room = free.saturating_sub(keep).min(DEMOTE_MOST);
    if room == 0 {
        return;
    }
    let bytes = crate::shadow::demote_cold(room, DEMOTE_IDLE_MS);
    if bytes != 0 {
        let total = DEMOTED.fetch_add(bytes, Relaxed) + bytes;
        tracing::info!(
            frame,
            demoted_mb = bytes >> 20,
            demoted_total_mb = total >> 20,
            "card memory: past the target: cold host copies of title buffers sent back to the PC's memory (LARP_CARD_DEMOTE=0 turns it off)"
        );
    }
}

/// The target the elastic pool budget steps against: the card's, or the recovery floor while
/// recovering, so the pool's budget shrinks back to its use instead of holding what the spill
/// left it.
fn elastic_target(f: Figures) -> u64 {
    if recovering() { Recovery::floor(f) } else { f.target() }
}

/// The pressure and the refusal count at its last step.
static PRESSURE: Mutex<(Pressure, u64)> = Mutex::new((Pressure::NEW, 0));

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
/// (LarpCity PR #5691: compaction cadence hook.)
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    // The recovery is stepped even without the title's pool.
    recovery_tick(frame);
    let Some((refused_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let Ok(mut g) = PRESSURE.try_lock() else { return };
    let (p, seen) = &mut *g;
    let refused = refused_total.saturating_sub(*seen);
    *seen = refused_total;
    let card_over = figures().is_some_and(|f| f.used > f.target());
    let card_past_budget = figures().is_some_and(|f| f.over_budget());
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    if frame % SUMMARY_FRAMES == 0 {
        summary(p.level, used, budget, refused);
    }
    let extra = pressure_extra();
    if let Some(level) = p.step(Sample { refused, pool_milli, card_over, card_past_budget, extra }) {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            refused,
            card_over,
            "streaming pressure: far streamed textures thinned to level {level} of {MOST_PRESSURE} (0: as the title \
             chooses); the nearest keep their detail longest"
        );
    }
    let level = p.level;
    drop(g);
    pressure_trim(frame, level, card_past_budget);
    demote_tick(frame, card_over);
    // The pool's budget follows a new scene's demand while the card has room
    // (`crate::pager` "The elastic budget"), outside the pressure's lock.
    if let Some(f) = figures() {
        crate::pager::elastic_tick(f.used, texture_heap_room(), elastic_target(f));
    }
}

/// Whether a fix for cards of 8 GB or less is on: `var` `0` never, `1` on any card, else the
/// system's budget is 8.5 GiB or under (an 8 GB card reports 7 to 7.6). Decided once, when the
/// card's figures are known.
pub(crate) fn small_card_fix(cell: &std::sync::OnceLock<bool>, var: &str) -> bool {
    if let Some(&on) = cell.get() {
        return on;
    }
    match std::env::var(var).ok().as_deref().map(str::trim) {
        Some("0") => *cell.get_or_init(|| false),
        Some("1") => *cell.get_or_init(|| true),
        _ => figures().is_some_and(|f| *cell.get_or_init(|| f.system <= (8 << 30) + (512 << 20))),
    }
}

/// Whether the pressure has a level 5 ([`EXTRA_PRESSURE`]): only with `LARP_PRESSURE_EXTRA=1`.
fn pressure_extra() -> bool {
    // Off unless asked for: on an RX 7600 it held the card nearer its budget but left every near
    // texture on the coarsest band, which made the game unplayable.
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PRESSURE_EXTRA").is_ok_and(|v| v.trim() == "1"))
}

/// Whether idle memory is trimmed under sustained pressure ([`pressure_trim`]): cards of 8 GB or
/// less. `LARP_PRESSURE_TRIM=0` turns it off, `1` on for any card.
fn pressure_trim_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    small_card_fix(&ON, "LARP_PRESSURE_TRIM")
}

/// Frames in a row at the top level with the card past its budget, for [`pressure_trim`].
static OVER_FRAMES: AtomicU64 = AtomicU64::new(0);
/// Frames of that before the first trim (about 10 s at 30 fps), and between two trims.
const TRIM_AFTER: u64 = 300;
const TRIM_EVERY: u64 = 300;

/// Under sustained pressure (the top level, the card past its budget for [`TRIM_AFTER`] frames),
/// lets go of what nothing holds and the card keeps anyway: the scratch chunks kept for the next
/// list and the card heaps of placed buffers that are empty (the one spare of each kind too).
/// Nothing else shrank in a 45-minute run of an RX 6600: the pools of geometry, copies and ray
/// tracing only grew. What is alive is the title's and stays; the textures' own pressure is
/// [`adaptive_drop`]. Said only when something went back.
fn pressure_trim(frame: u64, level: u32, card_past_budget: bool) {
    if level < MOST_PRESSURE || !card_past_budget {
        OVER_FRAMES.store(0, Relaxed);
        return;
    }
    let n = OVER_FRAMES.fetch_add(1, Relaxed) + 1;
    if n < TRIM_AFTER || (n - TRIM_AFTER) % TRIM_EVERY != 0 || !pressure_trim_on() {
        return;
    }
    let scratch = crate::host::trim_spare_chunks();
    let heaps = crate::heaps::trim_empty();
    if scratch + heaps != 0 {
        tracing::info!(
            frame,
            scratch_mb = scratch >> 20,
            heaps_mb = heaps >> 20,
            "card memory: past the budget at the top pressure for {} frames: idle scratch chunks and empty card heaps let go",
            n
        );
    }
}

/// Free space in the texture heaps the pool's next textures are placed in,
/// less one heap (the allocator keeps one empty): room under the card's
/// target for the elastic budget (`crate::pager`).
/// (LarpCity PR #5691.)
fn texture_heap_room() -> u64 {
    crate::texheap::bytes().map_or(0, |[heaps, taken]| {
        heaps.saturating_sub(taken).saturating_sub(crate::texheap::block())
    })
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
/// (LarpCity PR #5691.)
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64) {
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else { return };
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    // How much of the copy slabs is copies alive (the rest: dead ranges a
    // reuse of freed slots would give back), and the small-copy packing's
    // counts since the start (placed, heaps, refused, too big).
    let [slab_live, slab_kept, shared_live, shared_kept] = crate::ownedslab::stats();
    let [packed, packed_heaps, pack_refused, too_big] = crate::copyheaps::counts();
    tracing::info!(
        slab_live_mb = mb(slab_live),
        slab_kept_mb = mb(slab_kept),
        shared_slab_live_mb = mb(shared_live),
        shared_slab_kept_mb = mb(shared_kept),
        packed,
        packed_heaps,
        pack_refused,
        too_big,
        "copy slabs"
    );
    tracing::info!(
        pools = %pools,
        free_in_layer_heaps_mb = free,
        card_mb = mb(f.used),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        refused,
        level,
        // (Each host pipeline's code lies in the card's memory in no pool:
        // what the driver holds grows with them.)
        pipelines = { let [made, loaded, ..] = crate::pipeline::host_counts(); made + loaded },
        demoted_total_mb = mb(DEMOTED.load(Relaxed)),
        spill_recovering = recovering(),
        spill_recoveries = RECOVERIES.load(Relaxed),
        rt_structures_mb = mb(crate::rt::structure_bytes()[0]),
        rt_slabs_mb = mb(crate::rt::structure_bytes()[1]),
        "card memory summary"
    );
    crate::shadow::copies_line(DEMOTE_IDLE_MS);
    crate::pieces::memory_line();
    // The file `vram-counts-off.txt` beside the exe turns these off.
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*OFF.get_or_init(|| crate::perf_flags::beside_exe("vram-counts-off.txt")) {
        crate::shadow::owned_report_line();
        crate::resource::twin_report_line();
        let ram = crate::host::SCRATCH_IN_RAM.load(Relaxed);
        let card = crate::host::SCRATCH_ON_CARD[1].load(Relaxed);
        tracing::info!(made_in_ram_mb = mb(ram), made_on_card_mb = mb(card), "vram count: scratch chunks since the start");
    }
}

/// The streaming pressure's level now, for the menu and the panel.
/// (LarpCity PR #5691.)
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        larp_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// what those heaps grew by since the frame's look, stays at or under the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    let (Some(f), at_look) = look() else { return true };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    f.used + grown + bytes <= f.target()
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget ([`placement_cap`]). Copies are made as
/// the world loads, before its textures and targets are on the card: the
/// fifth is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn may_place(bytes: u64) -> bool {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    let Some(f) = look.figures else { return true };
    if bytes > placement_room_since(f, look.placed, upscaler_on()) {
        return false;
    }
    // nuestra: on a card under SHARE_UNDER the copies on it are held under a tenth of the budget, whatever
    // the card's use when they are made: made while the world loads they filled 1080 MB, nothing moves them
    // back, and the textures and targets that came after took the card past its budget (0x887A0005).
    if f.budget < SHARE_UNDER {
        let on_card = crate::hostmem::pool_bytes(crate::hostmem::Pool::Copies, crate::hostmem::Place::Card);
        if on_card.saturating_add(look.placed).saturating_add(bytes) > copies_most(f.budget) {
            return false;
        }
    }
    look.placed += bytes;
    true
}

fn placement_room_since(f: Figures, placed: u64, upscaler: bool) -> u64 {
    placement_cap(f.budget, upscaler).saturating_sub(f.used.saturating_add(placed))
}

/// The most the copies may hold on a card under [`SHARE_UNDER`]: a tenth of the budget (680 MB of an
/// 8 GB card's 6.8 GB budget, where a session ran with no removal; 1080 MB was removed).
/// `LARP_COPY_CARD_MB` overrides it (64 or more).
fn copies_most(budget: u64) -> u64 {
    static ASKED: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let asked = *ASKED.get_or_init(|| {
        std::env::var("LARP_COPY_CARD_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).map(|m| m.max(64) << 20)
    });
    asked.unwrap_or(budget / 10)
}

/// What the copies leave on a card under [`SHARE_UNDER`] for Ray
/// Reconstruction or frame generation, past the fifth: their own targets
/// and input copies, and what NGX and Streamline make for themselves, which
/// no pool names. An estimate, not a measurement: at a 1440p render the
/// guides are about 100 MB and frame generation's input copies 30 to 45 MB
/// a frame held, and the runtimes' own share is not reported.
const UPSCALER_ROOM: u64 = 512 << 20;

/// The use the copies placed on the card may bring the card's to: four
/// fifths of the budget, less [`UPSCALER_ROOM`] on a card under
/// [`SHARE_UNDER`] with Ray Reconstruction or frame generation on. A copy
/// past it is placed in the PC's memory, which costs reads over the bus;
/// past the budget the system pages and the device is removed.
fn placement_cap(budget: u64, upscaler: bool) -> u64 {
    let cap = match placement_percent(budget) {
        80 => budget / 10 * 8,
        pct => budget / 100 * pct,
    };
    if upscaler && budget < SHARE_UNDER { cap.saturating_sub(UPSCALER_ROOM) } else { cap }
}

/// The share of the budget, in percent, the placed copies may bring the card's use to: 80, or on a card
/// under [`SHARE_UNDER`] 65 (nuestra: an 8 GB card past its budget had 1.4 GB of copies on it, the rest
/// paged and the device was removed; a copy in the PC's memory costs reads over the bus instead).
/// `LARP_COPY_CAP_PCT` (30 to 90) overrides it.
fn placement_percent(budget: u64) -> u64 {
    static ASKED: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let asked = *ASKED.get_or_init(|| {
        std::env::var("LARP_COPY_CAP_PCT").ok().and_then(|v| v.trim().parse::<u64>().ok()).map(|p| p.clamp(30, 90))
    });
    asked.unwrap_or(if budget < SHARE_UNDER { 65 } else { 80 })
}

/// Whether Ray Reconstruction or frame generation is on, so takes card
/// memory of its own ([`placement_cap`]).
fn upscaler_on() -> bool {
    crate::rr::ready() || crate::dlssfg::generated_each() > 0
}

fn placement_room() -> u64 {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    look.figures.map_or(0, |f| placement_room_since(f, look.placed, upscaler_on()))
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`]. Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `LARP_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

/// Whether the small host copies are packed into heaps they share
/// (`crate::copyheaps`): on an AMD card whose budget is under
/// [`PACK_UNDER`] ([`packs_on`]), where a committed buffer of 64 KiB
/// takes 256 KiB. Packing saves memory and nothing else, so other cards make
/// each copy committed. `LARP_PACK_COPIES=1` or `0` says it for the run,
/// whatever the card. (From the jaxe fork, GPL-3.0-or-later, by way of
/// vodka-rdna #233.)
pub(crate) fn pack_copies() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_PACK_COPIES").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    static BY_CARD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_CARD.get() {
        Some(&pack) => pack,
        None => figures().is_some_and(|f| {
            *BY_CARD.get_or_init(|| packs_on(crate::host::host().is_some_and(|h| h.is_amd()), f.budget))
        }),
    })
}

/// [`pack_copies`]' rule by the card: an AMD card's, with a budget under
/// [`PACK_UNDER`].
fn packs_on(amd: bool, budget: u64) -> bool {
    amd && budget < PACK_UNDER
}

/// The budget under which small copies are packed ([`pack_copies`]): cards
/// up to 16 GB (vodka-rdna #233).
const PACK_UNDER: u64 = 17 << 30;

/// Whether the card's budget is under [`SHARE_UNDER`] (e.g. 8 GB GPUs),
/// independent of `LARP_ALIAS_SHARE`: used to pick smaller streamed-texture
/// pool blocks to curb heap slack and WDDM paging near the VRAM budget.
pub(crate) fn tight_budget() -> bool {
    static TIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match TIGHT.get() {
        Some(&tight) => tight,
        None => figures().is_some_and(|f| *TIGHT.get_or_init(|| f.budget < SHARE_UNDER)),
    }
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled, {} MB of them taken), {} MB in heaps of one \
             texture; compacted since the start: {moved} textures moved ({} MB), {dropped} kept ones dropped from \
             sparse heaps, {no_room} moves with no room",
            mb(pooled),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    // (larpcity/larp#4256)
    let heaps = heaps
        + &crate::texheap::empty_line().map_or(String::new(), |[spare, most, ceiling, oldest]| {
            format!(
                "; {spare} empty heaps kept (the oldest for {} s; at most {} MB of them at a look since the last line, \
                 under a ceiling of {} MB now)",
                oldest / 1000,
                mb(most),
                mb(ceiling)
            )
        });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    #[test]
    fn copies_are_packed_on_amd_cards_up_to_16_gb() {
        assert!(packs_on(true, 8 * GIB));
        assert!(packs_on(true, 15 * GIB));
        assert!(!packs_on(true, 24 * GIB));
        assert!(!packs_on(false, 8 * GIB));
    }
    /// A Series S-like budget: what the system gives an 8 GB card.
    const EIGHT_GB_BUDGET: u64 = 71 * GIB / 10;

    #[test]
    fn an_eight_gb_card_keeps_room_for_the_upscaler_and_frame_generation() {
        let plain = placement_cap(EIGHT_GB_BUDGET, false);
        let upscaled = placement_cap(EIGHT_GB_BUDGET, true);
        assert_eq!(plain, EIGHT_GB_BUDGET / 100 * 65, "with neither on, 65 hundredths on an 8 GB card");
        assert_eq!(plain - upscaled, UPSCALER_ROOM);
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 4 * GIB };
        assert_eq!(placement_room_since(f, 0, true), upscaled - 4 * GIB);
        assert_eq!(placement_room_since(f, 0, false), plain - 4 * GIB);
        // A placement that fits under the cap but eats the upscaler's room is refused.
        let f = Figures { used: upscaled, ..f };
        assert_eq!(placement_room_since(f, 0, true), 0);
        assert!(placement_room_since(f, 0, false) >= UPSCALER_ROOM);
    }

    #[test]
    fn cards_with_room_place_as_before_with_the_upscaler_on() {
        for budget in [SHARE_UNDER, 15 * GIB, 16 * GIB, 22 * GIB, 24 * GIB] {
            assert_eq!(placement_cap(budget, true), budget / 10 * 8, "budget {} MB", budget >> 20);
            assert_eq!(placement_cap(budget, false), budget / 10 * 8);
        }
    }

    #[test]
    fn the_target_is_unchanged_by_the_upscaler_room() {
        // (LarpCity PR #5691: the margin is a thirty-second now.)
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        assert_eq!(f.target(), EIGHT_GB_BUDGET - EIGHT_GB_BUDGET / 32);
    }

    // LarpCity PR #5691: the streaming pressure.
    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, card_over: false, card_past_budget: false, extra: false };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, card_over: false, card_past_budget: false, extra: false };

    fn run(p: &mut Pressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn far_bands_are_thinned_first_and_the_nearest_last() {
        for level in 0..=MOST_PRESSURE {
            for band in 0..3 {
                assert!(adaptive_drop(level, band) >= adaptive_drop(level, band + 1), "level {level} band {band}");
            }
            if level < MOST_PRESSURE {
                for band in 0..=3 {
                    assert!(adaptive_drop(level, band) <= adaptive_drop(level + 1, band));
                }
            }
        }
        assert_eq!((0..=3).map(|b| adaptive_drop(0, b)).collect::<Vec<_>>(), [0, 0, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(1, b)).collect::<Vec<_>>(), [1, 1, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(MOST_PRESSURE, b)).collect::<Vec<_>>(), [2, 2, 2, 2]);
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = Pressure::default();
        assert!(run(&mut p, CALM, 10_000).is_empty());
        assert!(run(&mut p, Sample { refused: 0, pool_milli: 950, card_over: false, card_past_budget: false, extra: false }, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run(&mut p, PRESSED, 1000).is_empty());
        // A full pool that takes what it asks for holds the level.
        assert!(run(&mut p, Sample { refused: 0, pool_milli: 990, card_over: false, card_past_budget: false, extra: false }, 10_000).is_empty());
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run(&mut p, CALM, 1), [3]);
        // The card past its target presses as refusals do.
        let mut q = Pressure::default();
        assert_eq!(run(&mut q, Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: false, extra: false }, RAISE_FRAMES), [1]);
    }

    #[test]
    fn a_small_cards_target_leaves_a_thirty_second_of_its_budget() {
        let f = |budget: u64| Figures { budget, system: budget, used: 0 };
        // A 6 GB laptop's budget: 5226 MB, the target 163 MB under it.
        assert_eq!(f(5226 << 20).target() >> 20, 5226 - 5226 / 32 - 1);
        // A small budget keeps the least margin.
        assert_eq!(f(4096 << 20).target(), (4096 - 160) << 20);
        // A large one a thirty-second.
        assert_eq!(f(16 << 30).target(), (16 << 30) - (512 << 20));
    }

    #[test]
    fn the_card_past_its_target_thins_far_bands_only_and_holds() {
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: false, extra: false };
        let mut p = Pressure::default();
        // Raised to the card's most and held there, however long.
        assert_eq!(run(&mut p, OVER, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, pool_milli: 1000, card_over: true, card_past_budget: false, extra: false };
        assert_eq!(run(&mut p, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run(&mut p, OVER, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = Pressure::default();
        run(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run(&mut p, PRESSED, RAISE_FRAMES);
            run(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }

    #[test]
    fn card_past_budget_climbs_to_the_top() {
        let mut p = Pressure::NEW;
        let past = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: true, extra: false };
        let levels = run(&mut p, past, RAISE_FRAMES * (MOST_PRESSURE + 2));
        assert_eq!(levels.last().copied(), Some(MOST_PRESSURE));
    }

    #[test]
    fn copies_most_is_a_tenth_of_an_eight_gb_budget() {
        assert_eq!(copies_most(6795 << 20), (6795u64 << 20) / 10);
    }

    #[test]
    fn a_small_card_past_its_budget_goes_one_level_past_the_top_and_others_do_not() {
        let past = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: true, extra: true };
        let mut p = Pressure::NEW;
        let levels = run(&mut p, past, RAISE_FRAMES * MOST_PRESSURE + EXTRA_FRAMES + 10);
        assert_eq!(levels, [1, 2, 3, 4, 5]);
        assert!(adaptive_drop(EXTRA_PRESSURE, 3) > adaptive_drop(MOST_PRESSURE, 3));
        // Refusals alone, or no extra level on the card, stay at the top.
        let mut q = Pressure::NEW;
        let refused = Sample { refused: 9, pool_milli: 1000, card_over: false, card_past_budget: false, extra: true };
        assert_eq!(run(&mut q, refused, 5_000).last().copied(), Some(MOST_PRESSURE));
        let mut r = Pressure::NEW;
        let plain = Sample { extra: false, ..past };
        assert_eq!(run(&mut r, plain, 5_000).last().copied(), Some(MOST_PRESSURE));
    }

    #[test]
    fn a_spill_recovers_until_the_use_is_under_the_floor() {
        const BUDGET: u64 = 6695 << 20;
        let at = |used| Some(Figures { budget: BUDGET, system: BUDGET, used });
        let f = at(0).unwrap();
        let floor = Recovery::floor(f);
        let mut r = Recovery::NEW;
        assert_eq!(r.step(at(BUDGET)), None, "at the budget is not past it");
        assert_eq!(r.step(at(BUDGET + 1)), Some(true));
        assert!(r.active());
        // Back at the target (6486 MB of the log): still recovering, however long.
        for _ in 0..(RECOVER_CALM * 3) {
            assert_eq!(r.step(at(f.target())), None);
        }
        // Under the floor for RECOVER_CALM frames: over.
        for _ in 0..RECOVER_CALM - 1 {
            assert_eq!(r.step(at(floor)), None);
        }
        assert_eq!(r.step(at(floor)), Some(false));
        assert!(!r.active());
        // One frame over the floor resets the count.
        r.step(at(BUDGET + 1));
        for _ in 0..RECOVER_CALM - 1 {
            r.step(at(floor));
        }
        r.step(at(floor + 1));
        assert_eq!(r.step(at(floor)), None);
        // Past the budget again: stays in, does not enter twice.
        assert_eq!(r.step(at(BUDGET + 1)), None);
        // No figures: nothing happens.
        assert_eq!(Recovery::NEW.step(None), None);
    }

    #[test]
    fn a_recovery_ends_without_the_floor_after_the_most_frames() {
        const BUDGET: u64 = 6695 << 20;
        let f = Figures { budget: BUDGET, system: BUDGET, used: BUDGET - (1 << 20) };
        let mut r = Recovery::NEW;
        r.step(Some(Figures { used: BUDGET + 1, ..f }));
        let ended = (0..RECOVER_MOST).filter_map(|_| r.step(Some(f))).collect::<Vec<_>>();
        assert_eq!(ended, [false]);
    }
}
