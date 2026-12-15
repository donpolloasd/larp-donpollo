//! Virtual drives over host folders: on the console, title storage is a
//! drive of its own, and titles build paths on that assumption.
//!
//! Every title import that takes a path is bound here. A path on a virtual
//! drive (`X:\..`, `X:/..`, `X:`, `\\?\X:\..`) is rewritten to the host
//! folder behind it and handed to the host's own function; any other path
//! goes to the host unchanged. A rewritten narrow path goes to the host's
//! wide twin, so host folders outside the ANSI code page work; never to our
//! wide wrapper, which would rewrite the host path a second time when its
//! drive letter is mounted too. Letters are chosen among those the host
//! does not use, so no host drive is hidden.
#![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]
#![allow(clippy::too_many_arguments)]

use std::ffi::{CStr, c_char, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};
use windows_sys::Win32::Storage::FileSystem::GetLogicalDrives;

use crate::{HleExport, HleModule, hle_export};

/// The host's own function: what the import would have been bound to.
macro_rules! host {
    ($dll:literal, $name:literal: $ty:ty) => {{
        static ADDRESS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let address = *ADDRESS.get_or_init(|| {
            crate::host::function($dll, $name)
                .unwrap_or_else(|| panic!("the host lacks {}!{}", $dll, $name))
        });
        // SAFETY: the host exports this function with this signature.
        unsafe { std::mem::transmute::<usize, $ty>(address) }
    }};
}
pub(crate) use host;

/// Mounted drives: upper-case letter and host root (UTF-16, no trailing
/// separator, no NUL).
static DRIVES: Mutex<Vec<(u16, Vec<u16>)>> = Mutex::new(Vec::new());

fn drives() -> MutexGuard<'static, Vec<(u16, Vec<u16>)>> {
    DRIVES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Gives the host folder `root` a drive letter (the same one if it already
/// has one): the highest letter neither the host nor another mount uses.
pub fn mount(root: &Path) -> Option<char> {
    let wide = root_wide(root);
    let mut drives = drives();
    if let Some(&(letter, _)) = drives.iter().find(|(_, r)| *r == wide) {
        return char::from_u32(letter.into());
    }
    // SAFETY: no arguments.
    let host = unsafe { GetLogicalDrives() };
    let letter = (b'D'..=b'Z').rev().find(|&l| {
        host >> (l - b'A') & 1 == 0 && !drives.iter().any(|(m, _)| *m == u16::from(l))
    })?;
    tracing::debug!(drive = %char::from(letter), root = %root.display(), "virtual drive: mounted");
    drives.push((letter.into(), wide));
    Some(letter.into())
}

/// Gives the host folder `root` a drive letter the console fixes (titles
/// open their package as `G:\..` and temporary files as `T:\..`). A host
/// drive of that letter is hidden from the title.
pub fn mount_at(letter: char, root: &Path) {
    let letter = letter.to_ascii_uppercase();
    let Some(index) = u32::from(letter)
        .checked_sub(u32::from('A'))
        .filter(|i| *i < 26)
    else {
        return;
    };
    // SAFETY: no arguments.
    let hides_host_drive = unsafe { GetLogicalDrives() } >> index & 1 != 0;
    tracing::debug!(drive = %letter, root = %root.display(), hides_host_drive, "virtual drive: mounted");
    let mut drives = drives();
    drives.retain(|(l, _)| u32::from(*l) != u32::from(letter));
    drives.push((letter as u16, root_wide(root)));
}

/// `root` as UTF-16, absolute, without trailing separators (a drive root
/// keeps its own).
fn root_wide(root: &Path) -> Vec<u16> {
    let root = std::path::absolute(root).unwrap_or_else(|_| root.to_owned());
    let mut wide: Vec<u16> = root.as_os_str().encode_wide().collect();
    while wide.len() > 3 && wide.last().is_some_and(|c| SEPARATORS.contains(c)) {
        wide.pop();
    }
    wide
}

const SEPARATORS: [u16; 2] = [b'\\' as u16, b'/' as u16];
const VERBATIM: [u16; 4] = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];

/// Host paths from this length on take the `\\?\` form, which lifts the
/// host's MAX_PATH limit (248 characters for a directory, 260 for a file).
const LONG: usize = 248;

/// `root` and the title's `tail` as a `\\?\` path. That form turns off the
/// host's own clean-up, so `/` becomes `\` and `.` and `..` are resolved
/// here (`..` stops at the root).
fn verbatim(root: &[u16], tail: &[u16]) -> Vec<u16> {
    let backslash = u16::from(b'\\');
    let mut out = if root.starts_with(&VERBATIM) {
        root.to_vec()
    } else if let Some(unc) = root.strip_prefix(&[backslash; 2][..]) {
        let mut out = VERBATIM.to_vec();
        out.extend("UNC\\".encode_utf16());
        out.extend_from_slice(unc);
        out
    } else {
        [&VERBATIM[..], root].concat()
    };
    while out.last() == Some(&backslash) {
        out.pop();
    }
    let dot = u16::from(b'.');
    let mut parts: Vec<&[u16]> = Vec::new();
    for part in tail.split(|c| SEPARATORS.contains(c)) {
        match part {
            [] => {}
            [d] if *d == dot => {}
            [d, e] if [*d, *e] == [dot; 2] => drop(parts.pop()),
            _ => parts.push(part),
        }
    }
    for part in parts {
        out.push(backslash);
        out.extend_from_slice(part);
    }
    out
}

/// The host path, NUL-terminated, for `path` (without its NUL) if it is on
/// a virtual drive.
pub(crate) fn translate(path: &[u16]) -> Option<Vec<u16>> {
    let (prefix, rest) = match path.strip_prefix(&VERBATIM[..]) {
        Some(rest) => (&VERBATIM[..], rest),
        None => (&[][..], path),
    };
    let &[letter, colon, ..] = rest else {
        return None;
    };
    if colon != u16::from(b':') {
        return None;
    }
    let letter = u8::try_from(letter).ok().filter(u8::is_ascii_alphabetic)?;
    let letter = u16::from(letter.to_ascii_uppercase());
    let drives = drives();
    let (_, root) = drives.iter().find(|(l, _)| *l == letter)?;
    let tail = &rest[2..];
    if prefix.is_empty() && root.len() + tail.len() >= LONG {
        let mut out = verbatim(root, tail);
        out.push(0);
        return Some(out);
    }
    let mut out = prefix.to_vec();
    out.extend_from_slice(root);
    // `X:` and `X:name` are relative to the root.
    if !tail.first().is_some_and(|c| SEPARATORS.contains(c)) {
        out.push(b'\\'.into());
    }
    let verbatim = !prefix.is_empty();
    out.extend(tail.iter().map(|&c| {
        if verbatim && c == u16::from(b'/') {
            b'\\'.into()
        } else {
            c
        }
    }));
    out.push(0);
    Some(out)
}

/// A title's wide path: the host path when it is on a virtual drive, else
/// the title's own pointer.
struct Wide(*const u16, Option<Vec<u16>>);

impl Wide {
    fn ptr(&self) -> *const u16 {
        self.1.as_ref().map_or(self.0, |p| p.as_ptr())
    }
}

fn wide(path: *const u16) -> Wide {
    if path.is_null() {
        return Wide(path, None);
    }
    // SAFETY: the title passes a NUL-terminated path.
    let path_slice = unsafe {
        let len = (0..).take_while(|&i| *path.add(i) != 0).count();
        std::slice::from_raw_parts(path, len)
    };
    let host = translate(path_slice);
    trace(path_slice, host.as_deref());
    Wide(path, host)
}

/// Every title path at trace level, with the host path if rewritten.
fn trace(path: &[u16], host: Option<&[u16]>) {
    tracing::trace!(
        path = %String::from_utf16_lossy(path),
        host = host.map(|h| String::from_utf16_lossy(&h[..h.len() - 1])),
        "title path: passed to the host"
    );
}

/// A narrow path (ANSI code page, as the host decodes it) on a virtual
/// drive, as a wide host path.
fn narrow(path: *const c_char) -> Option<Vec<u16>> {
    if path.is_null() {
        return None;
    }
    // SAFETY: the title passes a NUL-terminated path.
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    // The drive part is ASCII in every code page; decode only candidates.
    match bytes.strip_prefix(br"\\?\").unwrap_or(bytes) {
        [letter, b':', ..] if letter.is_ascii_alphabetic() => {}
        _ => {
            tracing::trace!(path = %String::from_utf8_lossy(bytes), "title path: passed to the host");
            return None;
        }
    }
    let len = i32::try_from(bytes.len()).ok()?;
    // SAFETY: sizing call, then a call with room for `n` units.
    let wide = unsafe {
        let n = MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0);
        let mut wide = vec![0u16; usize::try_from(n).ok()?];
        MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), n);
        wide
    };
    let host = translate(&wide);
    trace(&wide, host.as_deref());
    host
}

/// An ASCII mode string (`"rb"`, `"w, ccs=UTF-8"`) for a wide CRT call.
fn widen(mode: *const c_char) -> Vec<u16> {
    if mode.is_null() {
        return vec![0];
    }
    // SAFETY: a NUL-terminated mode string.
    let bytes = unsafe { CStr::from_ptr(mode) }.to_bytes();
    bytes.iter().map(|&b| u16::from(b)).chain([0]).collect()
}

type Handle = *mut c_void;
type File = *mut c_void;

// kernel32 and its file API sets.

pub extern "system" fn CreateFileW(
    path: *const u16,
    access: u32,
    share: u32,
    security: *const c_void,
    disposition: u32,
    flags: u32,
    template: Handle,
) -> Handle {
    let p = wide(path);
    let handle = host!("kernel32.dll", "CreateFileW": extern "system" fn(*const u16, u32, u32, *const c_void, u32, u32, Handle) -> Handle)(
        p.ptr(),
        access,
        share,
        security,
        disposition,
        flags,
        template,
    );
    if handle as isize != -1 && !path.is_null() {
        usage::opened(handle as usize, path);
    }
    handle
}

pub extern "system" fn CreateFileA(
    path: *const c_char,
    access: u32,
    share: u32,
    security: *const c_void,
    disposition: u32,
    flags: u32,
    template: Handle,
) -> Handle {
    match narrow(path) {
        Some(p) => {
            host!("kernel32.dll", "CreateFileW": extern "system" fn(*const u16, u32, u32, *const c_void, u32, u32, Handle) -> Handle)(
                p.as_ptr(),
                access,
                share,
                security,
                disposition,
                flags,
                template,
            )
        }
        None => {
            host!("kernel32.dll", "CreateFileA": extern "system" fn(*const c_char, u32, u32, *const c_void, u32, u32, Handle) -> Handle)(
                path,
                access,
                share,
                security,
                disposition,
                flags,
                template,
            )
        }
    }
}

/// Used by Bink.
pub extern "system" fn CreateFile2(
    path: *const u16,
    access: u32,
    share: u32,
    disposition: u32,
    params: *const c_void,
) -> Handle {
    let p = wide(path);
    host!("kernel32.dll", "CreateFile2": extern "system" fn(*const u16, u32, u32, u32, *const c_void) -> Handle)(
        p.ptr(),
        access,
        share,
        disposition,
        params,
    )
}

pub extern "system" fn DeleteFileA(path: *const c_char) -> i32 {
    match narrow(path) {
        Some(p) => {
            host!("kernel32.dll", "DeleteFileW": extern "system" fn(*const u16) -> i32)(p.as_ptr())
        }
        None => {
            host!("kernel32.dll", "DeleteFileA": extern "system" fn(*const c_char) -> i32)(path)
        }
    }
}

pub extern "system" fn DeleteFileW(path: *const u16) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "DeleteFileW": extern "system" fn(*const u16) -> i32)(p.ptr())
}

pub extern "system" fn RemoveDirectoryW(path: *const u16) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "RemoveDirectoryW": extern "system" fn(*const u16) -> i32)(p.ptr())
}

pub extern "system" fn SetFileAttributesW(path: *const u16, attributes: u32) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "SetFileAttributesW": extern "system" fn(*const u16, u32) -> i32)(
        p.ptr(),
        attributes,
    )
}

pub extern "system" fn GetFileAttributesA(path: *const c_char) -> u32 {
    match narrow(path) {
        Some(p) => {
            host!("kernel32.dll", "GetFileAttributesW": extern "system" fn(*const u16) -> u32)(
                p.as_ptr(),
            )
        }
        None => {
            host!("kernel32.dll", "GetFileAttributesA": extern "system" fn(*const c_char) -> u32)(
                path,
            )
        }
    }
}

pub extern "system" fn CreateDirectoryW(path: *const u16, security: *const c_void) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "CreateDirectoryW": extern "system" fn(*const u16, *const c_void) -> i32)(
        p.ptr(),
        security,
    )
}

pub extern "system" fn GetFileAttributesExW(
    path: *const u16,
    level: i32,
    info: *mut c_void,
) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "GetFileAttributesExW": extern "system" fn(*const u16, i32, *mut c_void) -> i32)(
        p.ptr(),
        level,
        info,
    )
}

pub extern "system" fn GetFileAttributesW(path: *const u16) -> u32 {
    let p = wide(path);
    host!("kernel32.dll", "GetFileAttributesW": extern "system" fn(*const u16) -> u32)(p.ptr())
}

pub extern "system" fn GetDiskFreeSpaceExW(
    path: *const u16,
    available: *mut u64,
    total: *mut u64,
    free: *mut u64,
) -> i32 {
    let p = wide(path);
    host!("kernel32.dll", "GetDiskFreeSpaceExW": extern "system" fn(*const u16, *mut u64, *mut u64, *mut u64) -> i32)(
        p.ptr(),
        available,
        total,
        free,
    )
}

/// Wants a volume root: a virtual drive answers for the host volume its
/// folder is on.
pub extern "system" fn GetDiskFreeSpaceW(
    root: *const u16,
    sectors_per_cluster: *mut u32,
    bytes_per_sector: *mut u32,
    free_clusters: *mut u32,
    clusters: *mut u32,
) -> i32 {
    let mut p = wide(root);
    if let Some(host) = &mut p.1
        && let [letter, colon, sep, ..] = host[..]
        && colon == u16::from(b':')
        && SEPARATORS.contains(&sep)
    {
        *host = vec![letter, colon, sep, 0];
    }
    host!("kernel32.dll", "GetDiskFreeSpaceW": extern "system" fn(*const u16, *mut u32, *mut u32, *mut u32, *mut u32) -> i32)(
        p.ptr(),
        sectors_per_cluster,
        bytes_per_sector,
        free_clusters,
        clusters,
    )
}

pub extern "system" fn FindFirstFileW(path: *const u16, data: *mut c_void) -> Handle {
    let p = wide(path);
    host!("kernel32.dll", "FindFirstFileW": extern "system" fn(*const u16, *mut c_void) -> Handle)(
        p.ptr(),
        data,
    )
}

pub extern "system" fn FindFirstFileExW(
    path: *const u16,
    level: i32,
    data: *mut c_void,
    search: i32,
    filter: *mut c_void,
    flags: u32,
) -> Handle {
    let p = wide(path);
    host!("kernel32.dll", "FindFirstFileExW": extern "system" fn(*const u16, i32, *mut c_void, i32, *mut c_void, u32) -> Handle)(
        p.ptr(),
        level,
        data,
        search,
        filter,
        flags,
    )
}

pub extern "system" fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32 {
    let (from, to) = (wide(from), wide(to));
    host!("kernel32.dll", "MoveFileExW": extern "system" fn(*const u16, *const u16, u32) -> i32)(
        from.ptr(),
        to.ptr(),
        flags,
    )
}

pub extern "system" fn SetCurrentDirectoryA(path: *const c_char) -> i32 {
    match narrow(path) {
        Some(p) => {
            host!("kernel32.dll", "SetCurrentDirectoryW": extern "system" fn(*const u16) -> i32)(
                p.as_ptr(),
            )
        }
        None => {
            host!("kernel32.dll", "SetCurrentDirectoryA": extern "system" fn(*const c_char) -> i32)(
                path,
            )
        }
    }
}

// The C runtime (ucrtbase, which the title's CRT imports bind to).

pub extern "C" fn _wfopen(path: *const u16, mode: *const u16) -> File {
    let p = wide(path);
    host!("ucrtbase.dll", "_wfopen": extern "C" fn(*const u16, *const u16) -> File)(p.ptr(), mode)
}

pub extern "C" fn _wfopen_s(out: *mut File, path: *const u16, mode: *const u16) -> i32 {
    let p = wide(path);
    host!("ucrtbase.dll", "_wfopen_s": extern "C" fn(*mut File, *const u16, *const u16) -> i32)(
        out,
        p.ptr(),
        mode,
    )
}

pub extern "C" fn _wfsopen(path: *const u16, mode: *const u16, share: i32) -> File {
    let p = wide(path);
    host!("ucrtbase.dll", "_wfsopen": extern "C" fn(*const u16, *const u16, i32) -> File)(
        p.ptr(),
        mode,
        share,
    )
}

// Kernel reads into title memory. The GPU side leaves blocks of title GPU
// buffers read-only to see the title's next write, and the kernel's writes
// fail there instead of faulting into its handler; the title's
// synchronous reads (title+0x313fc0) read straight into 4 KiB-aligned
// destinations and retry a failed `ReadFile` forever. So the destination
// is opened first. A block guarded again before the kernel writes it (the
// guard over all the views of a page protects other views from other
// threads) fails that `ReadFile`, and the title's retry opens it again;
// `fread` has no such retry and reads beside instead (see there).

pub extern "system" fn ReadFile(
    file: *mut c_void,
    buffer: *mut u8,
    len: u32,
    read: *mut u32,
    overlapped: *mut c_void,
) -> i32 {
    use windows_sys::Win32::Foundation::{ERROR_IO_PENDING, GetLastError, SetLastError};
    // Opened before the read; the consumers of the bytes are told once they
    // are in, whether the read succeeded or failed (part may be written).
    larp_gpu::kernel_write_begins(buffer as usize, len as usize);
    let (done, error) = {
        // The kernel's write into a page that is not mapped fails the read
        // with no fault a handler could wait out: no change of the runtime's
        // takes a view under these bytes away meanwhile (a view is taken
        // away whole and mapped again to change one page of it, `xmem.rs`).
        // A read that completes later (overlapped) is not held.
        let _held = larp_gpu::title_memory_reading(buffer as usize, len as usize);
        let started = std::time::Instant::now();
        let done = host!("kernel32.dll", "ReadFile": extern "system" fn(*mut c_void, *mut u8, u32, *mut u32, *mut c_void) -> i32)(
            file, buffer, len, read, overlapped,
        );
        usage::read(file as usize, u64::from(len), started.elapsed());
        // SAFETY: plain call.
        (done, unsafe { GetLastError() })
    };
    // An overlapped read still under way gets its bytes later, and nothing
    // here sees it end: its consumers are told now, before the bytes are in.
    // The title's callers read synchronously, so any such read says that
    // premise is wrong (said with their count, at each power of two).
    if done == 0 && error == ERROR_IO_PENDING {
        static PENDING: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = PENDING.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if n.is_power_of_two() {
            tracing::warn!(
                n,
                len,
                buffer = format_args!("{:#x}", buffer as usize),
                "ReadFile: an overlapped read into title memory completes later; its consumers are told before its bytes are in"
            );
        }
    }
    larp_gpu::kernel_wrote(buffer as usize, len as usize);
    // The title reads the read's own error, not one of the telling's.
    // SAFETY: plain call.
    unsafe { SetLastError(error) };
    done
}

/// The host CRT reads large requests straight into the caller's buffer
/// through the kernel, whose write fails on a guarded block instead of
/// faulting into the guard. So the bytes are read beside, a chunk at a time
/// (a caller may ask for far more than the file holds), and copied in from
/// user mode, where a guarded block faults into the guard like the title's
/// own writes. Returns the items read, as the CRT does; the bytes of a
/// partial last item are copied too, as the CRT leaves them.
pub extern "C" fn fread(buffer: *mut u8, size: usize, count: usize, stream: File) -> usize {
    let read = host!("ucrtbase.dll", "fread": extern "C" fn(*mut u8, usize, usize, File) -> usize);
    let total = size.saturating_mul(count);
    if buffer.is_null() || total == 0 {
        // The CRT's own checks and answer (EINVAL, or nothing to read).
        return read(buffer, size, count, stream);
    }
    const CHUNK: usize = 1 << 20;
    thread_local! {
        static BESIDE: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let cap = total.min(CHUNK);
    let read_into = |beside: &mut Vec<u8>| {
        if beside.len() < cap {
            if beside.capacity() < cap {
                let extra = cap - beside.len();
                beside.reserve_exact(extra);
            }
            beside.resize(cap, 0);
        }
        let mut done = 0;
        while done < total {
            let want = (total - done).min(CHUNK);
            let n = read(beside.as_mut_ptr(), 1, want, stream);
            if n > 0 {
                // Opened before the copy; the consumers are told once the bytes
                // are in.
                larp_gpu::kernel_write_begins(buffer as usize + done, n);
                // SAFETY: the caller's buffer holds `size * count` bytes, and
                // `done + n` is at most that.
                unsafe { std::ptr::copy_nonoverlapping(beside.as_ptr(), buffer.add(done), n) };
                larp_gpu::kernel_wrote(buffer as usize + done, n);
                done += n;
            }
            if n < want {
                break;
            }
        }
        if beside.capacity() > CHUNK {
            beside.clear();
            beside.shrink_to(CHUNK);
        }
        done / size
    };
    BESIDE
        .try_with(|cell| match cell.try_borrow_mut() {
            Ok(mut beside) => read_into(&mut beside),
            Err(_) => read_into(&mut vec![0u8; cap]),
        })
        .unwrap_or_else(|_| read_into(&mut vec![0u8; cap]))
}

pub extern "C" fn fopen(path: *const c_char, mode: *const c_char) -> File {
    match narrow(path) {
        Some(p) => host!("ucrtbase.dll", "_wfopen": extern "C" fn(*const u16, *const u16) -> File)(
            p.as_ptr(),
            widen(mode).as_ptr(),
        ),
        None => {
            host!("ucrtbase.dll", "fopen": extern "C" fn(*const c_char, *const c_char) -> File)(
                path, mode,
            )
        }
    }
}

pub extern "C" fn fopen_s(out: *mut File, path: *const c_char, mode: *const c_char) -> i32 {
    match narrow(path) {
        Some(p) => {
            host!("ucrtbase.dll", "_wfopen_s": extern "C" fn(*mut File, *const u16, *const u16) -> i32)(
                out,
                p.as_ptr(),
                widen(mode).as_ptr(),
            )
        }
        None => {
            host!("ucrtbase.dll", "fopen_s": extern "C" fn(*mut File, *const c_char, *const c_char) -> i32)(
                out, path, mode,
            )
        }
    }
}

/// `_open(path, flags[, mode])` is variadic; on x64 the optional integer
/// travels in the same register either way, so it is passed on as is.
pub extern "C" fn _open(path: *const c_char, flags: i32, mode: i32) -> i32 {
    match narrow(path) {
        Some(p) => host!("ucrtbase.dll", "_wopen": extern "C" fn(*const u16, i32, i32) -> i32)(
            p.as_ptr(),
            flags,
            mode,
        ),
        None => host!("ucrtbase.dll", "_open": extern "C" fn(*const c_char, i32, i32) -> i32)(
            path, flags, mode,
        ),
    }
}

/// See [`_open`]; used by libHttpClient.
pub extern "C" fn _wopen(path: *const u16, flags: i32, mode: i32) -> i32 {
    let p = wide(path);
    host!("ucrtbase.dll", "_wopen": extern "C" fn(*const u16, i32, i32) -> i32)(
        p.ptr(),
        flags,
        mode,
    )
}

pub extern "C" fn _wstat64(path: *const u16, stat: *mut c_void) -> i32 {
    let p = wide(path);
    host!("ucrtbase.dll", "_wstat64": extern "C" fn(*const u16, *mut c_void) -> i32)(p.ptr(), stat)
}

pub extern "C" fn _stat64i32(path: *const c_char, stat: *mut c_void) -> i32 {
    match narrow(path) {
        Some(p) => {
            host!("ucrtbase.dll", "_wstat64i32": extern "C" fn(*const u16, *mut c_void) -> i32)(
                p.as_ptr(),
                stat,
            )
        }
        None => {
            host!("ucrtbase.dll", "_stat64i32": extern "C" fn(*const c_char, *mut c_void) -> i32)(
                path, stat,
            )
        }
    }
}

pub extern "C" fn remove(path: *const c_char) -> i32 {
    match narrow(path) {
        Some(p) => host!("ucrtbase.dll", "_wremove": extern "C" fn(*const u16) -> i32)(p.as_ptr()),
        None => host!("ucrtbase.dll", "remove": extern "C" fn(*const c_char) -> i32)(path),
    }
}

pub extern "C" fn _wchmod(path: *const u16, mode: i32) -> i32 {
    let p = wide(path);
    host!("ucrtbase.dll", "_wchmod": extern "C" fn(*const u16, i32) -> i32)(p.ptr(), mode)
}

pub extern "C" fn _wutime64(path: *const u16, times: *mut c_void) -> i32 {
    let p = wide(path);
    host!("ucrtbase.dll", "_wutime64": extern "C" fn(*const u16, *mut c_void) -> i32)(
        p.ptr(),
        times,
    )
}

// The C++ library: `std::basic_filebuf::open` goes through `_Fiopen`.

const FIOPEN: &str = "?_Fiopen@std@@YAPEAU_iobuf@@PEBDHH@Z";
const FIOPEN_WIDE: &str = "?_Fiopen@std@@YAPEAU_iobuf@@PEB_WHH@Z";

/// `_Fiopen(const wchar_t* path, ios_base::openmode, int protection)`.
extern "C" fn fiopen_wide(path: *const u16, mode: i32, protection: i32) -> File {
    let p = wide(path);
    host!("msvcp140.dll", "?_Fiopen@std@@YAPEAU_iobuf@@PEB_WHH@Z": extern "C" fn(*const u16, i32, i32) -> File)(
        p.ptr(),
        mode,
        protection,
    )
}

/// `_Fiopen(const char* path, ios_base::openmode, int protection)`.
extern "C" fn fiopen(path: *const c_char, mode: i32, protection: i32) -> File {
    match narrow(path) {
        Some(p) => {
            host!("msvcp140.dll", "?_Fiopen@std@@YAPEAU_iobuf@@PEB_WHH@Z": extern "C" fn(*const u16, i32, i32) -> File)(
                p.as_ptr(),
                mode,
                protection,
            )
        }
        None => {
            host!("msvcp140.dll", "?_Fiopen@std@@YAPEAU_iobuf@@PEBDHH@Z": extern "C" fn(*const c_char, i32, i32) -> File)(
                path, mode, protection,
            )
        }
    }
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "files",
        dlls: &[
            "kernel32.dll",
            "kernelbase.dll",
            "api-ms-win-core-file-*",
            "api-ms-win-core-processenvironment-*",
            "ucrtbase.dll",
            "api-ms-win-crt-stdio-*",
            "api-ms-win-crt-filesystem-*",
            "api-ms-win-crt-time-*",
            "msvcp140.dll",
        ],
        exports: vec![
            hle_export!(ReadFile),
            hle_export!(fread),
            hle_export!(CreateFileW),
            hle_export!(CreateFileA),
            hle_export!(CreateFile2),
            hle_export!(DeleteFileA),
            hle_export!(DeleteFileW),
            hle_export!(RemoveDirectoryW),
            hle_export!(SetFileAttributesW),
            hle_export!(GetFileAttributesA),
            hle_export!(CreateDirectoryW),
            hle_export!(GetFileAttributesW),
            hle_export!(GetFileAttributesExW),
            hle_export!(GetDiskFreeSpaceExW),
            hle_export!(GetDiskFreeSpaceW),
            hle_export!(FindFirstFileW),
            hle_export!(FindFirstFileExW),
            hle_export!(MoveFileExW),
            hle_export!(SetCurrentDirectoryA),
            hle_export!(_wfopen),
            hle_export!(_wfopen_s),
            hle_export!(_wfsopen),
            hle_export!(fopen),
            hle_export!(fopen_s),
            hle_export!(_open),
            hle_export!(_wopen),
            hle_export!(_wstat64),
            hle_export!(_stat64i32),
            hle_export!(remove),
            hle_export!(_wchmod),
            hle_export!(_wutime64),
            HleExport {
                name: FIOPEN,
                address: fiopen as *const () as usize,
            },
            HleExport {
                name: FIOPEN_WIDE,
                address: fiopen_wide as *const () as usize,
            },
        ],
    }
}

/// Which of the package's files (`G:`) are read, how much and how long the
/// reads took: the title's `ReadFile`s and the storage emulation's reads,
/// every minute, the files that took longest first. Says which files the
/// stalls wait on. `LARP_FILE_USAGE=0`
/// turns it off.
pub(crate) mod usage {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::{Arc, OnceLock, RwLock};
    use std::time::Duration;

    #[derive(Default)]
    struct Entry {
        bytes: AtomicU64,
        nanos: AtomicU64,
        reads: AtomicU64,
        slow: AtomicU64,
    }

    struct Table {
        by_handle: RwLock<HashMap<usize, Arc<Entry>>>,
        by_name: RwLock<HashMap<String, Arc<Entry>>>,
    }

    fn table() -> Option<&'static Table> {
        static TABLE: OnceLock<Option<Table>> = OnceLock::new();
        TABLE
            .get_or_init(|| {
                if std::env::var("LARP_FILE_USAGE").is_ok_and(|v| v.trim() == "0") {
                    return None;
                }
                std::thread::Builder::new().name("larp-file-usage".into()).spawn(report).ok()?;
                Some(Table { by_handle: RwLock::default(), by_name: RwLock::default() })
            })
            .as_ref()
    }

    /// `path` (the title's, NUL-terminated) was opened as `handle`.
    pub(crate) fn opened(handle: usize, path: *const u16) {
        // SAFETY: a NUL-terminated path, as the title passed it.
        let path = unsafe {
            let len = (0..).take_while(|&i| *path.add(i) != 0).count();
            std::slice::from_raw_parts(path, len)
        };
        let path = path.strip_prefix(&super::VERBATIM[..]).unwrap_or(path);
        if !matches!(path, [g, c, ..] if (*g == u16::from(b'G') || *g == u16::from(b'g')) && *c == u16::from(b':')) {
            super::readahead::closed(handle);
            if let Some(t) = table() {
                t.by_handle.write().unwrap_or_else(|e| e.into_inner()).remove(&handle);
            }
            return;
        }
        super::readahead::opened(handle, String::from_utf16_lossy(path));
        let Some(t) = table() else { return };
        let name = String::from_utf16_lossy(&path[2..]).replace('/', "\\").to_lowercase();
        let entry = {
            let mut names = t.by_name.write().unwrap_or_else(|e| e.into_inner());
            names.entry(name).or_default().clone()
        };
        t.by_handle.write().unwrap_or_else(|e| e.into_inner()).insert(handle, entry);
    }

    /// A read of `bytes` from `handle` that took `took`.
    pub(crate) fn read(handle: usize, bytes: u64, took: Duration) {
        let Some(t) = table() else { return };
        let Some(entry) = t.by_handle.read().unwrap_or_else(|e| e.into_inner()).get(&handle).cloned() else {
            return;
        };
        entry.bytes.fetch_add(bytes, Relaxed);
        entry.nanos.fetch_add(took.as_nanos() as u64, Relaxed);
        entry.reads.fetch_add(1, Relaxed);
        if took >= Duration::from_millis(50) {
            entry.slow.fetch_add(1, Relaxed);
        }
    }

    fn report() {
        loop {
            std::thread::sleep(Duration::from_secs(60));
            let Some(t) = table() else { return };
            let mut rows: Vec<(String, u64, u64, u64, u64)> = t
                .by_name
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .iter()
                .map(|(n, e)| (n.clone(), e.bytes.load(Relaxed), e.nanos.load(Relaxed), e.reads.load(Relaxed), e.slow.load(Relaxed)))
                .filter(|r| r.3 > 0)
                .collect();
            if rows.is_empty() {
                continue;
            }
            rows.sort_by(|a, b| b.2.cmp(&a.2));
            let total: f64 = rows.iter().map(|r| r.2 as f64).sum::<f64>() / 1e9;
            let lines: Vec<String> = rows
                .iter()
                .take(15)
                .map(|(n, b, ns, r, s)| {
                    format!("{n} {:.0} MB {:.1} s {r} reads ({s} over 50 ms)", *b as f64 / 1048576.0, *ns as f64 / 1e9)
                })
                .collect();
            tracing::info!("file usage since the start, by time reading ({total:.1} s in all): {}", lines.join("; "));
        }
    }
}

/// Reads ahead what the last runs read (nuestro). The title reads its
/// archives in small pieces spread over files of gigabytes; on a hard disk
/// each first read is a seek (in one run 16,000 reads of `anim.rpf` and
/// `packs.rpf` took over 50 ms). The pieces read are noted in 1 MiB chunks
/// and kept in `readahead.txt` of the cache; at the next start a background
/// thread, at the system's background I/O priority, reads those chunks in
/// order, file by file, so the system's file cache (the PC's memory) holds
/// them before the title asks. Only the order and the time of disk reads
/// change; nothing the title reads is changed or kept by us.
/// `LARP_READAHEAD=0` turns it off; `LARP_READAHEAD_GB` caps what is read
/// ahead (default 8).
pub(crate) mod readahead {
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use std::io::{BufRead, Read, Seek, SeekFrom, Write};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    const CHUNK: u64 = 1 << 20;

    struct Notes {
        /// The title's path of each open file we note reads of.
        by_handle: HashMap<usize, String>,
        /// Chunks read per file (title path, lower case), files in the
        /// order first read.
        chunks: Vec<(String, BTreeSet<u64>)>,
        index: HashMap<String, usize>,
        /// Chunks the title waited on (a read of [`SLOW_MS`] or more):
        /// the phone's and the menus' files, the stutters' files. Read
        /// first at start-up and kept warm.
        slow: BTreeMap<(String, u64), u32>,
    }

    /// A title read this slow came from the disk, not the file cache.
    const SLOW_MS: u128 = 100;
    /// The most chunks read ahead and kept warm of those waited on: the ones
    /// waited on most often (the phone, opened again and again). On a slow
    /// disk nearly every read waits; all of them would be the whole game.
    const SLOW_MOST: usize = 1024;

    /// The [`SLOW_MOST`] chunks waited on most often.
    fn most_waited(slow: &BTreeMap<(String, u64), u32>) -> Vec<(String, u64)> {
        let mut all: Vec<_> = slow.iter().collect();
        all.sort_by(|a, b| b.1.cmp(a.1));
        all.into_iter().take(SLOW_MOST).map(|(k, _)| k.clone()).collect()
    }
    /// Of the start-up read ahead, the most one file may take before the
    /// others had their turn (a few big archives took all 8 GB before).
    const FILE_SHARE: u64 = 384 << 20;

    fn fresh() -> Notes {
        Notes { by_handle: HashMap::new(), chunks: Vec::new(), index: HashMap::new(), slow: BTreeMap::new() }
    }

    static NOTES: Mutex<Option<Notes>> = Mutex::new(None);
    static LIST: OnceLock<PathBuf> = OnceLock::new();
    static CHANGED: AtomicBool = AtomicBool::new(false);
    static AHEAD_BYTES: AtomicU64 = AtomicU64::new(0);
    /// When the title last read (ms since [`epoch`]): the start-up read
    /// ahead gives way while the title reads ([`give_way`]).
    static TITLE_READ_MS: AtomicU64 = AtomicU64::new(0);

    fn epoch() -> Instant {
        static AT: OnceLock<Instant> = OnceLock::new();
        *AT.get_or_init(Instant::now)
    }

    fn now_ms() -> u64 {
        epoch().elapsed().as_millis() as u64
    }

    /// Waits until the title has read nothing for [`QUIET`]: on a hard
    /// disk every read of ours beside one of the title's moves the head
    /// away from it (the start-up load of `core_bvh4.rpf` alone made 2,300
    /// reads over 50 ms with both reading). Only the gaps are ours.
    fn give_way() {
        const QUIET: u64 = 400;
        loop {
            let since = now_ms().saturating_sub(TITLE_READ_MS.load(Relaxed));
            if since >= QUIET {
                return;
            }
            std::thread::sleep(Duration::from_millis(QUIET - since));
        }
    }

    fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| !std::env::var("LARP_READAHEAD").is_ok_and(|v| matches!(v.trim(), "0" | "off")))
    }

    fn notes() -> std::sync::MutexGuard<'static, Option<Notes>> {
        NOTES.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn opened(handle: usize, path: String) {
        if !on() {
            return;
        }
        let mut g = notes();
        let n = g.get_or_insert_with(|| fresh());
        n.by_handle.insert(handle, path.to_lowercase());
    }

    pub(crate) fn closed(handle: usize) {
        if let Some(n) = notes().as_mut() {
            n.by_handle.remove(&handle);
        }
    }

    /// The title read `len` bytes at `offset` of `handle`.
    pub(crate) fn read(handle: usize, offset: u64, len: u64, took: Duration) {
        if !on() || len == 0 {
            return;
        }
        TITLE_READ_MS.store(now_ms(), Relaxed);
        let mut g = notes();
        let Some(n) = g.as_mut() else { return };
        let Some(path) = n.by_handle.get(&handle).cloned() else { return };
        let at = match n.index.get(&path) {
            Some(&i) => i,
            None => {
                n.chunks.push((path.clone(), BTreeSet::new()));
                n.index.insert(path, n.chunks.len() - 1);
                n.chunks.len() - 1
            }
        };
        let slow = took.as_millis() >= SLOW_MS;
        let (name, set) = &mut n.chunks[at];
        let name = name.clone();
        for c in offset / CHUNK..=(offset + len - 1) / CHUNK {
            if set.insert(c) {
                CHANGED.store(true, Relaxed);
            }
            trail::read(&name, c);
            if slow {
                *n.slow.entry((name.clone(), c)).or_insert(0) += 1;
                CHANGED.store(true, Relaxed);
            }
        }
    }

    /// Reads ahead what `dir`'s list names, then keeps the list up to date
    /// (once a minute), merged with what this run reads.
    pub(crate) fn start(dir: PathBuf) {
        if !on() || LIST.set(dir.join("readahead.txt")).is_err() {
            return;
        }
        let _ = std::thread::Builder::new().name("larp-readahead".into()).spawn(run);
    }

    fn load() -> Vec<(String, Vec<u64>)> {
        let Some(path) = LIST.get() else { return Vec::new() };
        let Ok(f) = std::fs::File::open(path) else { return Vec::new() };
        std::io::BufReader::new(f)
            .lines()
            .map_while(Result::ok)
            .filter_map(|l| {
                let (name, list) = l.split_once('\t')?;
                let chunks: Vec<u64> = list.split(',').filter_map(|c| c.parse().ok()).collect();
                (!chunks.is_empty()).then(|| (name.to_string(), chunks))
            })
            .collect()
    }

    fn save() {
        let Some(path) = LIST.get() else { return };
        if !CHANGED.swap(false, Relaxed) {
            return;
        }
        let text = {
            let g = notes();
            let Some(n) = g.as_ref() else { return };
            let mut s = String::new();
            for (name, set) in &n.chunks {
                if set.is_empty() {
                    continue;
                }
                s.push_str(name);
                s.push('\t');
                s.push_str(&set.iter().map(u64::to_string).collect::<Vec<_>>().join(","));
                s.push('\n');
            }
            let slow: String = n.slow.iter().map(|((name, c), times)| format!("{name}\t{c}\t{times}\n")).collect();
            (s, slow)
        };
        let (text, slow) = text;
        write(path, &text);
        write(&slow_path(path), &slow);
    }

    fn write(path: &std::path::Path, text: &str) {
        let tmp = path.with_extension("tmp");
        let ok = std::fs::File::create(&tmp).and_then(|mut f| f.write_all(text.as_bytes())).is_ok();
        if ok {
            let _ = std::fs::rename(&tmp, path);
        }
    }

    fn slow_path(list: &std::path::Path) -> PathBuf {
        list.with_file_name("readahead-slow.txt")
    }

    fn load_slow() -> BTreeMap<(String, u64), u32> {
        let Some(path) = LIST.get() else { return BTreeMap::new() };
        let Ok(f) = std::fs::File::open(slow_path(path)) else { return BTreeMap::new() };
        std::io::BufReader::new(f)
            .lines()
            .map_while(Result::ok)
            .filter_map(|l| {
                // `name, chunk, times`; a list of before has no times (1).
                let mut parts = l.rsplitn(3, '\t');
                let last = parts.next()?;
                let mid = parts.next()?;
                match parts.next() {
                    Some(name) => Some(((name.to_string(), mid.parse().ok()?), last.parse().ok()?)),
                    None => Some(((mid.to_string(), last.parse().ok()?), 1)),
                }
            })
            .collect()
    }

    /// Reads the chunks the title waited on; `quiet` gives way to the
    /// title first. Bytes read.
    fn read_slow(slow: &[(String, u64)], files: &mut HashMap<String, std::fs::File>, buf: &mut [u8], quiet: bool) -> u64 {
        let mut bytes = 0;
        for (name, c) in slow {
            if !files.contains_key(name) {
                let Some(f) = open(name) else { continue };
                files.insert(name.clone(), f);
            }
            let f = files.get_mut(name).expect("just put");
            if quiet {
                give_way();
            }
            if f.seek(SeekFrom::Start(c * CHUNK)).is_ok() {
                if let Ok(n) = f.read(&mut buf[..CHUNK as usize]) {
                    bytes += n as u64;
                }
            }
        }
        bytes
    }

    fn run() {
        let list = load();
        let slow = load_slow();
        // What the last runs read stays listed: merged in, in their order.
        {
            let mut g = notes();
            let n = g.get_or_insert_with(|| fresh());
            for (name, chunks) in &list {
                let at = *n.index.entry(name.clone()).or_insert_with(|| {
                    n.chunks.push((name.clone(), BTreeSet::new()));
                    n.chunks.len() - 1
                });
                n.chunks[at].1.extend(chunks.iter().copied());
            }
            for (k, times) in &slow {
                *n.slow.entry(k.clone()).or_insert(0) += times;
            }
        }
        // The system's background I/O priority: the title's reads go first.
        // SAFETY: a plain call on our own thread.
        unsafe {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
            SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
        }
        let cap = std::env::var("LARP_READAHEAD_GB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(8)
            .saturating_mul(1 << 30);
        // The title's drive is mounted once the title is loaded: wait for
        // it (two minutes at most), or no path of the list opens.
        if let Some((name, _)) = list.first() {
            let wide: Vec<u16> = name.encode_utf16().collect();
            let waited = Instant::now();
            while super::translate(&wide).is_none() && waited.elapsed() < Duration::from_secs(120) {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        let _ = epoch();
        // The lists are kept up to date apart from the read ahead below,
        // which gives way to the title and may not end while it plays.
        let _ = std::thread::Builder::new().name("larp-readahead-save".into()).spawn(|| loop {
            std::thread::sleep(Duration::from_secs(60));
            save();
            trail::save();
        });
        // The route is followed from the start, beside the read ahead.
        trail::start();
        let started = Instant::now();
        let (mut bytes, mut files) = (0u64, 0usize);
        let mut buf = vec![0u8; CHUNK as usize * 4];
        // What the title waited on comes first: the phone, the menus, the
        // places it stuttered.
        let mut handles = HashMap::new();
        let slow = most_waited(&slow);
        let slow_bytes = read_slow(&slow, &mut handles, &mut buf, true);
        if !slow.is_empty() {
            tracing::info!(chunks = slow.len(), mb = slow_bytes >> 20, seconds = started.elapsed().as_secs(), "readahead: what the title waited on last time is in the PC's file cache");
        }
        bytes += slow_bytes;
        'files: for (name, chunks) in &list {
            if bytes >= cap {
                break;
            }
            let Some(mut f) = open(name) else { continue };
            files += 1;
            let mut file_bytes = 0u64;
            // Runs of neighbouring chunks, read in one go each.
            let mut i = 0;
            while i < chunks.len() {
                let first = chunks[i];
                let mut last = first;
                while i + 1 < chunks.len() && chunks[i + 1] == last + 1 && last + 1 - first < 4 {
                    i += 1;
                    last = chunks[i];
                }
                i += 1;
                let len = ((last - first + 1) * CHUNK) as usize;
                give_way();
                if f.seek(SeekFrom::Start(first * CHUNK)).is_err() {
                    continue 'files;
                }
                match f.read(&mut buf[..len]) {
                    Ok(0) | Err(_) => continue 'files,
                    Ok(n) => {
                        bytes += n as u64;
                        file_bytes += n as u64;
                        AHEAD_BYTES.store(bytes, Relaxed);
                    }
                }
                if bytes >= cap {
                    break 'files;
                }
                if file_bytes >= FILE_SHARE {
                    continue 'files;
                }
            }
        }
        if !list.is_empty() {
            tracing::info!(
                files,
                mb = bytes >> 20,
                seconds = started.elapsed().as_secs(),
                "readahead: what the last runs read is in the PC's file cache now"
            );
        }
        // The chunks waited on are read again every five minutes: what the
        // route and the title read since may have pushed them out of the
        // file cache. Ones still there cost no disk read.
        let mut minutes = 0u32;
        loop {
            std::thread::sleep(Duration::from_secs(60));
            minutes += 1;
            if minutes % 5 == 0 {
                let now: Vec<(String, u64)> = notes().as_ref().map(|n| most_waited(&n.slow)).unwrap_or_default();
                read_slow(&now, &mut handles, &mut buf, true);
            }
        }
    }

    /// The title's path, opened as the title would (our drives mapped).
    fn open(name: &str) -> Option<std::fs::File> {
        const GENERIC_READ: u32 = 0x8000_0000;
        const FILE_SHARE_READ: u32 = 1;
        const OPEN_EXISTING: u32 = 3;
        const FILE_FLAG_SEQUENTIAL_SCAN: u32 = 0x0800_0000;
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let handle = super::host!("kernel32.dll", "CreateFileW": extern "system" fn(*const u16, u32, u32, *const std::ffi::c_void, u32, u32, super::Handle) -> super::Handle)(
            super::wide(wide.as_ptr()).ptr(),
            GENERIC_READ,
            FILE_SHARE_READ,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_SEQUENTIAL_SCAN,
            std::ptr::null_mut(),
        );
        if handle as isize == -1 {
            return None;
        }
        // SAFETY: a handle we just opened and nobody else owns.
        Some(unsafe { <std::fs::File as std::os::windows::io::FromRawHandle>::from_raw_handle(handle) })
    }

    /// Reads ahead along the route of the last run (nuestro). The order in
    /// which the title first read each chunk last time is kept in
    /// `readahead-trail.txt`; when it first reads one of those chunks now,
    /// the [`AHEAD`] chunks that came next last time are read in the
    /// background, so a road or a mission taken again finds the next
    /// district's files in the PC's file cache. (No position of the player
    /// is known to us: the order of reads stands in for it.)
    mod trail {
        use std::collections::{HashMap, HashSet};
        use std::io::{BufRead, Read, Seek, SeekFrom, Write};
        use std::sync::mpsc::{Receiver, Sender, channel};
        use std::sync::{Mutex, OnceLock};

        use super::{CHUNK, LIST};

        /// Chunks read ahead past one the title reads (32 MB).
        const AHEAD: usize = 32;
        /// The least a run's route must hold to replace the kept one.
        const LEAST: usize = 256;

        struct Prev {
            route: Vec<(String, u64)>,
            at: HashMap<(String, u64), usize>,
        }

        static PREV: OnceLock<Prev> = OnceLock::new();
        static NOW: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());
        static SEND: Mutex<Option<Sender<usize>>> = Mutex::new(None);

        fn path() -> Option<std::path::PathBuf> {
            LIST.get().map(|l| l.with_file_name("readahead-trail.txt"))
        }

        /// Chunks this run has read (only the first read of each counts).
        static SEEN: Mutex<Option<HashSet<(String, u64)>>> = Mutex::new(None);

        /// The title read chunk `c` of `name`.
        pub(super) fn read(name: &str, c: u64) {
            let key = (name.to_string(), c);
            {
                let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
                if !seen.get_or_insert_with(HashSet::new).insert(key.clone()) {
                    return;
                }
            }
            if let Ok(mut now) = NOW.try_lock() {
                now.push(key);
            }
            let Some(prev) = PREV.get() else { return };
            let Some(&i) = prev.at.get(&(name.to_string(), c)) else { return };
            if let Some(s) = SEND.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                let _ = s.send(i);
            }
        }

        pub(super) fn start() {
            let Some(p) = path() else { return };
            let route: Vec<(String, u64)> = std::fs::File::open(&p)
                .map(|f| {
                    std::io::BufReader::new(f)
                        .lines()
                        .map_while(Result::ok)
                        .filter_map(|l| {
                            let (n, c) = l.rsplit_once('\t')?;
                            Some((n.to_string(), c.parse().ok()?))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if route.is_empty() {
                return;
            }
            let at = route.iter().enumerate().map(|(i, k)| (k.clone(), i)).collect();
            tracing::info!(chunks = route.len(), "readahead: following the last run's route");
            let _ = PREV.set(Prev { route, at });
            let (tx, rx) = channel();
            *SEND.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
            let _ = std::thread::Builder::new().name("larp-readahead-route".into()).spawn(move || work(rx));
        }

        fn work(rx: Receiver<usize>) {
            // SAFETY: a plain call on our own thread.
            unsafe {
                use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
                SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
            }
            let Some(prev) = PREV.get() else { return };
            let mut done: HashSet<usize> = HashSet::new();
            let mut files: HashMap<String, std::fs::File> = HashMap::new();
            let mut buf = vec![0u8; CHUNK as usize];
            let (mut chunks, mut last_said) = (0u64, std::time::Instant::now());
            while let Ok(i) = rx.recv() {
                for j in i + 1..(i + 1 + AHEAD).min(prev.route.len()) {
                    if !done.insert(j) {
                        continue;
                    }
                    let (name, c) = &prev.route[j];
                    if !files.contains_key(name) {
                        let Some(f) = super::open(name) else { continue };
                        files.insert(name.clone(), f);
                    }
                    let f = files.get_mut(name).expect("just put");
                    if f.seek(SeekFrom::Start(c * CHUNK)).is_ok() && f.read(&mut buf).is_ok() {
                        chunks += 1;
                    }
                }
                if last_said.elapsed().as_secs() >= 300 {
                    last_said = std::time::Instant::now();
                    tracing::info!(mb = chunks, "readahead: read ahead along the route so far");
                }
            }
        }

        /// Keeps this run's route for the next when it is long enough.
        pub(super) fn save() {
            let Some(p) = path() else { return };
            let text = {
                let now = NOW.lock().unwrap_or_else(|e| e.into_inner());
                if now.len() < LEAST {
                    return;
                }
                now.iter().map(|(n, c)| format!("{n}\t{c}\n")).collect::<String>()
            };
            let tmp = p.with_extension("tmp");
            if std::fs::File::create(&tmp).and_then(|mut f| f.write_all(text.as_bytes())).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }
}
