//! What this process holds, read from the system.

/// In MB (10^6 bytes).
pub struct Memory {
    /// Memory only this process holds: private bytes on Windows, physical footprint on macOS (as in Activity Monitor).
    pub held: f64,
    /// Pages in main memory now. On macOS also pages that were freed but not taken back, and clean pages of files.
    pub resident: f64,
    pub peak: f64,
    /// Blocks the program has allocated and not freed. This is the figure that proves or excludes a leak.
    pub in_use: f64,
}

#[cfg(windows)]
fn in_use() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Summary {
        size: u32,
        allocated: usize,
        committed: usize,
        reserved: usize,
        max_reserve: usize,
    }
    unsafe extern "system" {
        fn GetProcessHeaps(count: u32, heaps: *mut isize) -> u32;
        fn HeapSummary(heap: isize, flags: u32, summary: *mut Summary) -> i32;
    }
    let mut heaps = [0isize; 64];
    // SAFETY: the buffer has the stated length; every heap returned belongs to this process
    let count = unsafe { GetProcessHeaps(heaps.len() as u32, heaps.as_mut_ptr()) } as usize;
    let allocated = |&heap: &isize| {
        let mut s = Summary { size: size_of::<Summary>() as u32, ..Default::default() };
        // SAFETY: Summary has the layout of HEAP_SUMMARY and states its own size
        assert_ne!(unsafe { HeapSummary(heap, 0, &mut s) }, 0, "HeapSummary failed");
        s.allocated as f64 / 1e6
    };
    heaps[..count.min(heaps.len())].iter().map(allocated).sum()
}

#[cfg(target_os = "macos")]
fn in_use() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Statistics {
        blocks: u32,
        in_use: usize,
        max_in_use: usize,
        allocated: usize,
    }
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut libc::c_void, statistics: *mut Statistics);
    }
    let mut s = Statistics::default();
    // SAFETY: layout of malloc_statistics_t; a null zone means the sum of all zones
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut s) };
    s.in_use as f64 / 1e6
}

#[cfg(windows)]
pub fn now() -> Memory {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        rest: [usize; 6],
        private: usize,
    }
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, size: u32) -> i32;
    }
    let mut c = Counters { size: size_of::<Counters>() as u32, ..Default::default() };
    // SAFETY: Counters has the layout of PROCESS_MEMORY_COUNTERS_EX and states its own size
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.size) };
    Memory { held: c.private as f64 / 1e6, resident: c.working_set as f64 / 1e6, peak: c.peak_working_set as f64 / 1e6, in_use: in_use() }
}

/// The same kernel figures as `task_info(TASK_VM_INFO)`: `phys_footprint` and `resident_size`.
#[cfg(target_os = "macos")]
pub fn now() -> Memory {
    // SAFETY: plain data, filled by the call; the flavour matches the struct
    let (info, status) = unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        let status = libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut info).cast());
        (info, status)
    };
    assert_eq!(status, 0, "proc_pid_rusage failed");
    Memory {
        held: info.ri_phys_footprint as f64 / 1e6,
        resident: info.ri_resident_size as f64 / 1e6,
        peak: info.ri_lifetime_max_phys_footprint as f64 / 1e6,
        in_use: in_use(),
    }
}

/// Asks the allocator to give freed pages back to the system. Returns the MB it says it returned.
#[cfg(target_os = "macos")]
pub fn relieve() -> f64 {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut libc::c_void, goal: usize) -> usize;
    }
    // SAFETY: documented in malloc/malloc.h: a null zone means all zones, goal 0 means as much as possible
    unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) as f64 / 1e6 }
}
/// The same for Windows, which does not say how much it returned.
#[cfg(windows)]
pub fn relieve() -> f64 {
    #[repr(C)]
    struct Optimize {
        version: u32,
        flags: u32,
    }
    unsafe extern "system" {
        fn HeapSetInformation(heap: isize, class: i32, information: *const Optimize, length: usize) -> i32;
        fn GetProcessHeaps(count: u32, heaps: *mut isize) -> u32;
        fn HeapCompact(heap: isize, flags: u32) -> usize;
    }
    const HEAP_OPTIMIZE_RESOURCES: i32 = 3;
    let mut heaps = [0isize; 64];
    // SAFETY: HEAP_OPTIMIZE_RESOURCES_INFORMATION, version 1; a null heap means all heaps; the heaps belong to this process
    unsafe {
        HeapSetInformation(0, HEAP_OPTIMIZE_RESOURCES, &Optimize { version: 1, flags: 0 }, size_of::<Optimize>());
        let count = GetProcessHeaps(heaps.len() as u32, heaps.as_mut_ptr()) as usize;
        for &heap in &heaps[..count.min(heaps.len())] {
            HeapCompact(heap, 0);
        }
    }
    0.0
}
