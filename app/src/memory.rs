//! This process's private memory, read through the Win32 process API.

use std::ffi::c_void;

type Handle = *mut c_void;

/// `PROCESS_MEMORY_COUNTERS_EX` from psapi.h.
#[repr(C)]
#[derive(Default)]
struct Counters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn K32GetProcessMemoryInfo(process: Handle, counters: *mut Counters, size: u32) -> i32;
}

fn to_megabytes(bytes: usize) -> u64 {
    (bytes as u64) / (1024 * 1024)
}

/// Private bytes of this process in MB; 0 if the query fails.
pub fn app_megabytes() -> u64 {
    let mut counters = Counters::default();
    let size = std::mem::size_of::<Counters>() as u32;
    counters.cb = size;
    // SAFETY: the pseudo-handle from GetCurrentProcess is always valid and
    // `counters` is a correctly sized, initialized PROCESS_MEMORY_COUNTERS_EX.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
    if ok == 0 {
        return 0;
    }
    to_megabytes(counters.private_usage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bytes_to_megabytes() {
        assert_eq!(to_megabytes(0), 0);
        assert_eq!(to_megabytes(480 * 1024 * 1024 + 5), 480);
    }

    #[test]
    fn reports_something_for_this_process() {
        assert!(app_megabytes() > 0);
    }
}
