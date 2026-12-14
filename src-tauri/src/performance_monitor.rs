//! Read-only snapshots of the Rust host process, not the WebView2 process tree.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSample {
    pid: u32,
    tick_ms: u64,
    cpu_ms: f64,
    working_set_bytes: Option<u64>,
    logical_cpus: usize,
}

#[cfg(windows)]
mod win {
    use super::NativeSample;
    use std::{ffi::c_void, mem::size_of};
    #[repr(C)]
    #[derive(Default)]
    struct FileTime { low: u32, high: u32 }
    impl FileTime { fn ticks(&self) -> u64 { (u64::from(self.high) << 32) | u64::from(self.low) } }
    #[repr(C)]
    #[derive(Default)]
    struct MemoryCounters {
        cb: u32, page_fault_count: u32, peak_working_set_size: usize, working_set_size: usize,
        quota_peak_paged_pool_usage: usize, quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize, quota_non_paged_pool_usage: usize,
        pagefile_usage: usize, peak_pagefile_usage: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetTickCount64() -> u64;
        fn GetProcessTimes(process: *mut c_void, creation: *mut FileTime, exit: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut MemoryCounters, size: u32) -> i32;
        fn GetActiveProcessorCount(group: u16) -> u32;
    }
    pub fn snapshot() -> Result<NativeSample, String> {
        let (mut creation, mut exit, mut kernel, mut user) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
        let mut counters = MemoryCounters { cb: size_of::<MemoryCounters>() as u32, ..Default::default() };
        // Current-process pseudo handle requires no close. Buffers have Win32 C layout.
        unsafe {
            let process = GetCurrentProcess();
            if GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let tick_ms = GetTickCount64();
            let logical_cpus = GetActiveProcessorCount(0xffff) as usize;
            if logical_cpus == 0 { return Err("Processor count unavailable".into()); }
            let memory_ok = K32GetProcessMemoryInfo(process, &mut counters, size_of::<MemoryCounters>() as u32) != 0;
            Ok(NativeSample { pid: std::process::id(), tick_ms, cpu_ms: (kernel.ticks() as f64 + user.ticks() as f64) / 10_000.0,
                working_set_bytes: memory_ok.then_some(counters.working_set_size as u64), logical_cpus })
        }
    }
}
#[tauri::command]
pub fn performance_snapshot() -> Result<NativeSample, String> {
    #[cfg(windows)] { win::snapshot() }
    #[cfg(not(windows))] { Err("Native performance counters are Windows-only".into()) }
}
