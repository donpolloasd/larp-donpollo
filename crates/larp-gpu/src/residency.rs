//! Residency priorities of the card memory the layer makes.
//!
//! Past its budget, the system moves allocations of the process out of the
//! card's memory into the PC's, and the card then reads them over the bus.
//! Without a priority the system has no way to tell a render target the
//! next pass writes from a streamed texture no draw has read for a minute,
//! and it may move either. `ID3D12Device1::SetResidencyPriority` tells it
//! which to keep: the system moves allocations of lower priority first.
//!
//! What every frame reads or writes is given [`HIGH`]: the alias pool's
//! heaps (render targets and the textures of the title's passes), the
//! title's texture objects, the fed graphics heap, binding's scratch and
//! tables, and what frame generation and sharpening make. Everything else
//! (streamed textures, geometry, host copies of title memory, ray tracing)
//! keeps the default, normal, except by type ([`types_on`]): ray tracing's committed buffers and the
//! card's heaps of placed buffers are critical and the host copies of title memory elevated.
//! Diagnostics' memory is given low priority.
//! A priority is set once, where the object is counted
//! (`crate::hostmem::committed`, `crate::hostmem::heap`), and only for
//! objects in the card's memory: objects that own their memory (heaps and
//! committed resources), never placed resources.
//!
//! Only the order of demotion changes: nothing is made, dropped or kept
//! that would not be otherwise, and a priority changes nothing while the
//! process is within its budget. The textures D3D12 Memory Allocator places
//! (`crate::texheap`) are not counted here and keep the default.
//!
//! `LARP_RESIDENCY_PRIORITY=0` (or `off`) sets none, as before.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use crate::hostmem::{Place, Pool};

/// The priority of what every frame uses. Above it the system's
/// documentation advises against (`MAXIMUM` is not guaranteed).
const HIGH: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_HIGH;
/// The priority of memory the game can do without.
const LOW: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_LOW;
/// Critical, by type (Jaxe `residency.rs`, as vodka-rdna `bdfbcd7` and larp-more-better `rt.rs`
/// take it): the card's heaps of placed buffers and the ray tracing's committed buffers. The
/// system moves these last. `MAXIMUM`, the top of the system's own five levels.
const CRITICAL: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_MAXIMUM;
/// Elevated, by type (vodka-rdna `copyheaps.rs`): the host copies of title memory, above normal
/// and under [`HIGH`].
const ELEVATED: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY(0x9800_0000_u32 as i32);

/// Whether the by-type priorities ([`CRITICAL`], [`ELEVATED`]) are set: `LARP_RESIDENCY_TYPES=0`
/// leaves those objects at normal, as before. Past the budget the system moved the textures
/// first and then, among the rest, whatever it chose (an RX 6600's geometry, copies and ray
/// tracing, of which the log of a 2 h 15 min run fell from 30 to 11 fps).
fn types_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_RESIDENCY_TYPES", "residency priorities by type: card buffer heaps and ray tracing critical, copies elevated")
}

/// The priority of `pool`'s memory in the card, or `None` for the default
/// (normal, no call).
pub(crate) fn of(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::RayTracing if types_on() => Some(CRITICAL),
        Pool::Copies if types_on() => Some(ELEVATED),
        _ => of_pool(pool),
    }
}

/// The priority the pool has apart from the types ([`of`]): what `heaps::zeroed_buffer` goes
/// by, since it places only buffers that need no object of their own.
pub(crate) fn of_pool(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => Some(HIGH),
        Pool::Diagnostics => Some(LOW),
        Pool::Streamed
        | Pool::RayReconstruction
        | Pool::Copies
        | Pool::Geometry
        | Pool::RayTracing
        | Pool::Upload
        | Pool::ReadBack => None,
    }
}

/// Gives a heap of placed buffers in the card's memory ([`crate::heaps`]) [`CRITICAL`] priority,
/// as vodka-rdna's `buffer_heap` does: placed buffers cannot have one of their own.
pub(crate) fn critical_heap(heap: &ID3D12Heap) {
    if !on() || !types_on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let (Ok(device), Ok(pageable)) = (host.device.cast::<ID3D12Device1>(), heap.cast::<ID3D12Pageable>()) else {
        failed(Pool::Geometry, "no ID3D12Device1 or not a pageable object");
        return;
    };
    // SAFETY: one live heap of this device and its priority.
    match unsafe { device.SetResidencyPriority(1, &Some(pageable), &CRITICAL) } {
        Ok(()) => {
            SET.fetch_add(1, Relaxed);
        }
        Err(e) => failed(Pool::Geometry, &e.to_string()),
    }
}

/// Whether priorities are set (`LARP_RESIDENCY_PRIORITY`).
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_RESIDENCY_PRIORITY", "residency priorities of the card memory the frame uses")
}

/// Objects given a priority, and calls that failed.
static SET: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

/// Gives `object` (a heap or a committed resource, just made for `pool`
/// at `place`) its pool's priority, if it has one and lies in the card.
pub(crate) fn set(object: &ID3D12Object, pool: Pool, place: Place) {
    if place != Place::Card {
        return;
    }
    let Some(priority) = of(pool) else { return };
    if !on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let (Ok(device), Ok(pageable)) = (host.device.cast::<ID3D12Device1>(), object.cast::<ID3D12Pageable>()) else {
        failed(pool, "no ID3D12Device1 or not a pageable object");
        return;
    };
    // SAFETY: one live pageable object of this device and its priority.
    match unsafe { device.SetResidencyPriority(1, &Some(pageable), &priority) } {
        Ok(()) => {
            if SET.fetch_add(1, Relaxed) == 0 {
                tracing::info!(
                    "residency priority: the card memory every frame uses (alias pool, texture objects, fed heap, \
                     binding, frame generation, sharpening) is kept in the card ahead of the rest when the system \
                     moves memory out (LARP_RESIDENCY_PRIORITY=0 turns it off)"
                );
            }
        }
        Err(e) => failed(pool, &e.to_string()),
    }
}

/// Counts a failure and says the first.
fn failed(pool: Pool, why: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    FAILED.fetch_add(1, Relaxed);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(pool = pool.name(), why, "residency priority: not set (said once; counted)");
    }
}

/// Objects given a priority so far, and those whose call failed.
pub(crate) fn counts() -> (u64, u64) {
    (SET.load(Relaxed), FAILED.load(Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_pools_are_high_and_the_rest_default() {
        for pool in crate::hostmem::POOLS {
            let want = match pool {
                Pool::RayTracing => Some(CRITICAL),
                Pool::Copies => Some(ELEVATED),
                Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => {
                    Some(D3D12_RESIDENCY_PRIORITY_HIGH)
                }
                Pool::Diagnostics => Some(D3D12_RESIDENCY_PRIORITY_LOW),
                _ => None,
            };
            assert_eq!(of(pool), want, "{pool:?}");
        }
    }

    #[test]
    fn high_stays_below_maximum() {
        assert!(HIGH.0 < D3D12_RESIDENCY_PRIORITY_MAXIMUM.0);
        assert!(LOW.0 < D3D12_RESIDENCY_PRIORITY_NORMAL.0);
        // The system reads them as unsigned.
        let u = |p: D3D12_RESIDENCY_PRIORITY| p.0 as u32;
        assert!(u(D3D12_RESIDENCY_PRIORITY_NORMAL) < u(ELEVATED) && u(ELEVATED) < u(HIGH));
        assert!(u(HIGH) < u(CRITICAL));
    }
}
