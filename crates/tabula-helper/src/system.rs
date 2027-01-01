// SPDX-License-Identifier: AGPL-3.0-only
//! What the operating system does for us. The only place with `unsafe`.

#[cfg(not(windows))]
pub use elsewhere::*;
#[cfg(windows)]
pub use windows::*;

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "calls of the Windows API; each block says why it is sound"
)]
mod windows {
    use std::io;
    use std::mem::{size_of, zeroed};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command};
    use std::time::Duration;

    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, GetProcessTimes};

    pub struct Job(#[allow(dead_code, reason = "closing it ends the helper")] OwnedHandle);

    impl Job {
        pub fn around(child: &Child, memory: usize) -> io::Result<Self> {
            // SAFETY: both pointers may be null: default security, no name.
            let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: a fresh handle that nobody else owns.
            let job = unsafe { OwnedHandle::from_raw_handle(raw) };
            // SAFETY: a plain structure of numbers, for which zero is valid.
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_PROCESS_MEMORY
                | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
            limits.BasicLimitInformation.ActiveProcessLimit = 1;
            limits.ProcessMemoryLimit = memory;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            // SAFETY: `limits` lives through the call and `size` is its size; both handles are open.
            let is_set = unsafe {
                SetInformationJobObject(
                    raw,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size,
                ) != 0
                    && AssignProcessToJobObject(raw, child.as_raw_handle()) != 0
            };
            if is_set {
                Ok(Job(job))
            } else {
                Err(io::Error::last_os_error())
            }
        }
    }

    pub fn without_window(command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW);
    }

    pub fn without_crash_dialogs() {
        // SAFETY: changes a setting of this process only.
        unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    }

    pub fn processor_time(child: &Child) -> Option<Duration> {
        let mut times = [FILETIME::default(); 4];
        let [made, ended, kernel, user] = &mut times;
        // SAFETY: four places to write to, and the handle is open as long as `child` lives.
        let is_read = unsafe { GetProcessTimes(child.as_raw_handle(), made, ended, kernel, user) };
        let steps =
            |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        // In steps of 100 ns.
        (is_read != 0).then(|| Duration::from_nanos((steps(times[2]) + steps(times[3])) * 100))
    }

    pub fn most_memory(child: &Child) -> usize {
        let mut memory = PROCESS_MEMORY_COUNTERS::default();
        let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        // SAFETY: as above, and `size` is the size of `memory`.
        unsafe { K32GetProcessMemoryInfo(child.as_raw_handle(), &mut memory, size) };
        memory.PeakPagefileUsage
    }
}

// shortcut: only the clock limits a helper here, and nothing its memory. macOS needs its own way before it ships there.
#[cfg(not(windows))]
mod elsewhere {
    use std::io;
    use std::process::{Child, Command};
    use std::time::Duration;

    pub struct Job;

    impl Job {
        pub fn around(_: &Child, _: usize) -> io::Result<Self> {
            Ok(Job)
        }
    }

    pub fn without_window(_: &mut Command) {}

    pub fn without_crash_dialogs() {}

    pub fn processor_time(_: &Child) -> Option<Duration> {
        None
    }

    pub fn most_memory(_: &Child) -> usize {
        0
    }
}
