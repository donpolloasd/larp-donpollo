//! Where the processor's time goes, thread by thread: `LARP_CPU_SAMPLE=<file>`
//! samples the instruction pointer of every thread that is running, for
//! [`WINDOW`] of every [`EVERY`], and appends the sums to the file: the
//! title's code, this layer's and the host's libraries' apart. Nothing is
//! done without the variable. Outside the windows the only thread it adds
//! sleeps, so frame rates are to be read there.
//!
//! The file, one window after another: `W <seconds since the start> <window ms>`,
//! then per thread `T <id> <per cent of a processor> <samples> <name>`, then
//! per thread and place `S <id> <samples> <module+rva>`. Of the busiest
//! [`WALKED`] threads, running or waiting, the stacks too, every [`WALK`]:
//! `R <microseconds into the window> <id> <thousands of cycles since the last>
//! <module+rva>;...`, innermost first: who waits for whom within a frame.

//!
//! Per thread too, from the system's own table: `K <id> <kernel ms> <user ms>
//! <context switches> <priority> <looks> <ready> <running>`: the times and
//! switches of the window, and in how many of the looks (every [`LOOK`]) the
//! thread stood ready with no processor to run on, or ran.

use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, CONTEXT_CONTROL_AMD64, GetThreadContext};
use windows_sys::Win32::System::Threading::{
    OpenThread, ResumeThread, SuspendThread, THREAD_GET_CONTEXT, THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
};

use crate::crash::locate;
use crate::stacks::{Aligned, frames_of, name_of, thread_ids};

/// How long a window is, how often one begins, and the time between samples.
const WINDOW: Duration = Duration::from_secs(5);
const EVERY: Duration = Duration::from_secs(60);
const STEP: Duration = Duration::from_millis(5);

/// The threads whose stacks are walked, those that ran most in the window's
/// first [`PICK`], how often, and the frames kept of each.
const WALKED: usize = 24;
const PICK: Duration = Duration::from_millis(500);
const WALK: Duration = Duration::from_millis(15);
const FRAMES: usize = 14;

/// The title's main thread (0: not known yet) and three places of its code:
/// the return address in the wait of a task-graph join, and those of a job
/// worker's call of its job and of its sleep. Set by `larp-hle` `joinwake`.
static MAIN: AtomicU32 = AtomicU32::new(0);
static PLACES: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

/// Names the title's main thread, whose stack is then walked in every window
/// however little it runs, and the places (see [`PLACES`]) by which a window
/// says what ran while that thread waited in a join.
pub fn sample_main_thread(id: u32, join: usize, job: usize, idle: usize) {
    for (to, v) in PLACES.iter().zip([join, job, idle]) {
        to.store(v, Relaxed);
    }
    MAIN.store(id, Relaxed);
}

/// What the job workers did in the walks that found the main thread waiting
/// in a join: by job (the job's own code), how many of those walks had it
/// running, in how many it was the only job running, and in how many it stood
/// in this layer's code or below it.
#[derive(Default, Debug, PartialEq)]
struct Waited {
    walks: u32,
    joins: u32,
    /// Walks of a join in which no job ran at all.
    none: u32,
    jobs: HashMap<u64, [u32; 3]>,
}

/// Sums `walks` (each sweep begins with the main thread's). `waits`: whether a
/// place is the system's wait; `ours`: whether it is this layer's code.
fn waited(
    walks: &[(u64, u32, u64, Vec<u64>)],
    main: u32,
    [join, job, idle]: [u64; 3],
    mut waits: impl FnMut(u64) -> bool,
    mut ours: impl FnMut(u64) -> bool,
) -> Waited {
    let mut out = Waited::default();
    for sweep in walks.chunk_by(|_, next| next.1 != main) {
        if sweep[0].1 != main {
            continue;
        }
        out.walks += 1;
        if !sweep[0].3.contains(&join) {
            continue;
        }
        out.joins += 1;
        let mut running: Vec<(u64, bool)> = Vec::new();
        for (_, _, _, frames) in &sweep[1..] {
            let Some(at) = frames.iter().position(|&f| f == job) else { continue };
            if at == 0 || frames.contains(&idle) || waits(frames[0]) {
                continue;
            }
            running.push((frames[at - 1], frames[..at].iter().any(|&f| ours(f))));
        }
        out.none += u32::from(running.is_empty());
        for &(what, port) in &running {
            let n = out.jobs.entry(what).or_default();
            n[0] += 1;
            n[1] += u32::from(running.len() == 1);
            n[2] += u32::from(port);
        }
    }
    out
}

/// How often the system's table of threads is read.
const LOOK: Duration = Duration::from_millis(50);

/// A thread is sampled at a step if it ran at least this many cycles since
/// the step before (about 0.15 ms): the others stand in a wait.
const RAN: u64 = 600_000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryThreadCycleTime(thread: HANDLE, cycles: *mut u64) -> i32;
}

struct Thread {
    id: u32,
    handle: HANDLE,
    first: u64,
    last: u64,
    seen: Vec<u64>,
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(class: u32, out: *mut u8, len: u32, needed: *mut u32) -> i32;
}

/// A thread in the system's table: times in 100 ns, switches, priority, state.
#[derive(Clone, Copy)]
struct Known {
    kernel: u64,
    user: u64,
    switches: u32,
    priority: i32,
    state: u32,
}

/// The table's entries of this process's threads, by id. `room` is kept
/// between calls.
fn known(room: &mut Vec<u64>) -> HashMap<u32, Known> {
    /// `SystemProcessInformation`; a process's entry has its id at 0x50 and
    /// its threads from 0x100 on, 0x50 bytes each (x64).
    const PROCESSES: u32 = 5;
    const THREADS: usize = 0x100;
    const THREAD: usize = 0x50;
    let mut found = HashMap::new();
    let mut needed = 0u32;
    loop {
        // SAFETY: writes at most the length given, into words of ours.
        let status =
            unsafe { NtQuerySystemInformation(PROCESSES, room.as_mut_ptr().cast(), (room.len() * 8) as u32, &mut needed) };
        if status >= 0 {
            break;
        }
        // STATUS_INFO_LENGTH_MISMATCH: more room, up to 64 MB.
        if status as u32 != 0xC000_0004 || needed as usize > 64 << 20 {
            return found;
        }
        room.resize(needed as usize / 8 + 8192, 0);
    }
    let end = (needed as usize).min(room.len() * 8);
    let base = room.as_ptr().cast::<u8>();
    let word = |at: usize| -> u32 {
        // SAFETY: only asked within `end` (checked by the callers below).
        unsafe { base.add(at).cast::<u32>().read_unaligned() }
    };
    let long = |at: usize| u64::from(word(at)) | u64::from(word(at + 4)) << 32;
    let mut at = 0;
    while at + THREADS <= end {
        if long(at + 0x50) == u64::from(std::process::id()) {
            for t in (0..word(at + 4) as usize).map(|i| at + THREADS + i * THREAD) {
                if t + THREAD > end {
                    break;
                }
                found.insert(long(t + 0x30) as u32, Known {
                    kernel: long(t),
                    user: long(t + 8),
                    priority: word(t + 0x38) as i32,
                    switches: word(t + 0x40),
                    state: word(t + 0x44),
                });
            }
            break;
        }
        match word(at) as usize {
            0 => break,
            next => at += next,
        }
    }
    found
}

fn cycles(thread: HANDLE) -> u64 {
    let mut n = 0;
    // SAFETY: a thread handle of ours with query rights; writes `n`.
    unsafe { QueryThreadCycleTime(thread, &mut n) };
    n
}

/// Reads `LARP_CPU_SAMPLE` and, if set, starts the sampling thread.
pub fn sample_cpu_on_schedule() {
    let Some(path) = std::env::var_os("LARP_CPU_SAMPLE").filter(|p| !p.is_empty()) else { return };
    let start = Instant::now();
    let _ = std::thread::Builder::new().name("larp cpu sampler".into()).spawn(move || {
        let Ok(mut file) = std::fs::File::create(&path) else { return };
        loop {
            std::thread::sleep(EVERY - WINDOW);
            let text = window(start);
            if file.write_all(text.as_bytes()).and_then(|()| file.flush()).is_err() {
                return;
            }
        }
    });
}

fn window(start: Instant) -> String {
    let mut threads: Vec<Thread> = thread_ids()
        .into_iter()
        .filter_map(|id| {
            // SAFETY: opens a thread of our own process.
            let handle =
                unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id) };
            if handle.is_null() {
                return None;
            }
            let now = cycles(handle);
            // (Room for every step: nothing allocates while a thread is suspended.)
            let steps = (WINDOW.as_millis() / STEP.as_millis()) as usize;
            Some(Thread { id, handle, first: now, last: now, seen: Vec::with_capacity(steps) })
        })
        .collect();
    let began = Instant::now();
    // SAFETY: reads the time stamp counter, which thread cycle times are counted in.
    let tsc = unsafe { core::arch::x86_64::_rdtsc() };
    // SAFETY: zeroed is a valid CONTEXT.
    let mut context = Aligned(unsafe { std::mem::zeroed::<CONTEXT>() });
    let mut walked: Vec<(u32, HANDLE, u64)> = Vec::new();
    let mut walks: Vec<(u64, u32, u64, Vec<u64>)> = Vec::new();
    let mut last_walk = Duration::ZERO;
    let mut room: Vec<u64> = Vec::new();
    let first_known = known(&mut room);
    let mut last_known = first_known.clone();
    let mut last_look = began.elapsed();
    let mut looks = 0u32;
    // Per thread: looks that found it ready, and running.
    let mut stood: HashMap<u32, (u32, u32)> = HashMap::new();
    while began.elapsed() < WINDOW {
        std::thread::sleep(STEP);
        let at = began.elapsed();
        if walked.is_empty() && at >= PICK {
            let mut most: Vec<_> = threads.iter().map(|t| (t.last.saturating_sub(t.first), t.id, t.handle)).collect();
            most.sort_unstable_by_key(|t| std::cmp::Reverse(t.0));
            // The main thread first: it runs little and waits, and each sweep begins with it.
            let main = MAIN.load(Relaxed);
            most.sort_by_key(|t| t.1 != main);
            walked.extend(most.into_iter().take(WALKED).map(|(_, id, handle)| (id, handle, cycles(handle))));
        }
        if !walked.is_empty() && at.saturating_sub(last_walk) >= WALK {
            last_walk = at;
            for (id, handle, last) in &mut walked {
                let now = cycles(*handle);
                let us = began.elapsed().as_micros() as u64;
                let (mut frames, _) = frames_of(*handle);
                frames.truncate(FRAMES);
                walks.push((us, *id, now.saturating_sub(*last) / 1000, frames));
                *last = now;
            }
        }
        if at.saturating_sub(last_look) >= LOOK {
            last_look = at;
            looks += 1;
            last_known = known(&mut room);
            for (&id, k) in &last_known {
                /// `KTHREAD_STATE`: ready, running, and ready on a processor's
                /// own list (deferred ready).
                const READY: u32 = 1;
                const RUNNING: u32 = 2;
                const DEFERRED_READY: u32 = 7;
                let s = stood.entry(id).or_default();
                s.0 += u32::from(matches!(k.state, READY | DEFERRED_READY));
                s.1 += u32::from(k.state == RUNNING);
            }
        }
        for t in &mut threads {
            let now = cycles(t.handle);
            let ran = now.saturating_sub(t.last);
            t.last = now;
            if ran < RAN || t.seen.len() == t.seen.capacity() {
                continue;
            }
            context.0.ContextFlags = CONTEXT_CONTROL_AMD64;
            // SAFETY: suspends, reads and resumes a thread that is not this
            // one; nothing between the two allocates or takes a lock.
            let got = unsafe {
                if SuspendThread(t.handle) == u32::MAX {
                    continue;
                }
                let got = GetThreadContext(t.handle, &mut context.0) != 0;
                ResumeThread(t.handle);
                got
            };
            if got {
                t.seen.push(context.0.Rip);
            }
        }
    }
    // SAFETY: as above.
    let all = unsafe { core::arch::x86_64::_rdtsc() }.saturating_sub(tsc).max(1) as f64;
    let mut text = format!("W {:.0} {}\n", start.elapsed().as_secs_f64(), began.elapsed().as_millis());
    let mut places: HashMap<u64, String> = HashMap::new();
    for t in &threads {
        let share = 100.0 * t.last.saturating_sub(t.first) as f64 / all;
        if share >= 0.2 {
            text += &format!("T {} {share:.1} {} {}\n", t.id, t.seen.len(), name_of(t.handle));
            if let (Some(a), Some(b)) = (first_known.get(&t.id), last_known.get(&t.id)) {
                let (ready, running) = stood.get(&t.id).copied().unwrap_or_default();
                text += &format!(
                    "K {} {} {} {} {} {looks} {ready} {running}\n",
                    t.id,
                    b.kernel.saturating_sub(a.kernel) / 10_000,
                    b.user.saturating_sub(a.user) / 10_000,
                    b.switches.wrapping_sub(a.switches),
                    b.priority,
                );
            }
            let mut sums: HashMap<u64, u32> = HashMap::new();
            for &rip in &t.seen {
                *sums.entry(rip).or_default() += 1;
            }
            for (rip, n) in sums {
                let place = places.entry(rip).or_insert_with(|| locate(rip as usize));
                text += &format!("S {} {n} {place}\n", t.id);
            }
        }
        // SAFETY: we opened it.
        unsafe { CloseHandle(t.handle) };
    }
    let main = MAIN.load(Relaxed);
    if main != 0 {
        let marks = PLACES.each_ref().map(|p| p.load(Relaxed) as u64);
        let mut name = |pc: u64| places.entry(pc).or_insert_with(|| locate(pc as usize)).clone();
        let own = name(sample_cpu_on_schedule as *const () as u64);
        let own = own.split('+').next().unwrap_or_default().to_owned();
        let names: HashMap<u64, String> = walks.iter().flat_map(|w| &w.3).map(|&pc| (pc, name(pc))).collect();
        let is = |pc: u64, of: &str| names.get(&pc).is_some_and(|n| n.split('+').next() == Some(of));
        let sums = waited(&walks, main, marks, |pc| is(pc, "ntdll.dll") || is(pc, "win32u.dll"), |pc| is(pc, &own));
        if sums.joins > 0 {
            let mut jobs: Vec<_> = sums.jobs.iter().collect();
            jobs.sort_unstable_by_key(|(_, n)| std::cmp::Reverse((n[1], n[0])));
            let share = |n: u32| 100 * n / sums.joins;
            let list: Vec<String> = jobs
                .iter()
                .take(8)
                .map(|(pc, n)| {
                    let what = names.get(pc).map_or("?", String::as_str);
                    format!("{what} {}% (alone {}%, in the port {}%)", share(n[0]), share(n[1]), 100 * n[2] / n[0])
                })
                .collect();
            tracing::info!(
                "main thread's waits (5 s window): in a task join {}% of {} looks; meanwhile no job ran in {}%; jobs that ran: {}",
                100 * sums.joins / sums.walks,
                sums.walks,
                share(sums.none),
                list.join("; ")
            );
        }
    }
    for (us, id, ran, frames) in walks {
        text += &format!("R {us} {id} {ran} ");
        for pc in frames {
            text += places.entry(pc).or_insert_with(|| locate(pc as usize));
            text.push(';');
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
#[test]
fn what_ran_while_the_main_thread_waited_is_counted_by_job() {
    const JOIN: u64 = 1;
    const JOB: u64 = 2;
    const IDLE: u64 = 3;
    const WAIT: u64 = 9;
    const PORT: u64 = 50;
    let walks = vec![
        // In a join; one job runs in the port, another waits, a third worker sleeps.
        (0, 7, 0, vec![WAIT, JOIN]),
        (0, 8, 0, vec![PORT, 20, JOB]),
        (0, 9, 0, vec![WAIT, 21, JOB]),
        (0, 10, 0, vec![WAIT, IDLE]),
        // In a join with nothing running.
        (1, 7, 0, vec![WAIT, JOIN]),
        (1, 8, 0, vec![WAIT, IDLE]),
        // Not in a join.
        (2, 7, 0, vec![30]),
        (2, 8, 0, vec![20, JOB]),
    ];
    let got = waited(&walks, 7, [JOIN, JOB, IDLE], |pc| pc == WAIT, |pc| pc == PORT);
    assert_eq!(got, Waited { walks: 3, joins: 2, none: 1, jobs: HashMap::from([(20, [1, 1, 1])]) });
}

#[cfg(test)]
#[test]
fn the_system_table_has_this_thread_running() {
    // SAFETY: a plain query.
    let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let all = known(&mut Vec::new());
    assert_eq!(all[&id].state, 2);
    assert!((1..=31).contains(&all[&id].priority));
}
