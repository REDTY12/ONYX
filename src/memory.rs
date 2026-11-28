use serde::Serialize;
use std::collections::HashSet;
use sysinfo::{Pid,ProcessesToUpdate, System};

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> *mut std::ffi::c_void;
    fn OpenProcess(
        dwDesiredAccess: u32,
        bInheritHandle: i32,
        dwProcessId: u32,
    ) -> *mut std::ffi::c_void;
    fn CloseHandle(hObject: *mut std::ffi::c_void) -> i32;
    fn K32EmptyWorkingSet(hProcess: *mut std::ffi::c_void) -> i32;
    fn SetProcessWorkingSetSize(
        hProcess: *mut std::ffi::c_void,
        dwMinimumWorkingSetSize: usize,
        dwMaximumWorkingSetSize: usize,
    ) -> i32;
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryStats {
    pub host_ram_mb: f64,
    pub webview_ram_mb: f64,
    pub total_ram_mb: f64,
    pub process_count: usize,
}

pub struct MemoryController {
    sys: System,
    root_pid: u32,
}

impl MemoryController {
    pub fn new() -> Self {
        Self {
            sys: System::new(),
            root_pid: std::process::id(),
        }
    }

    fn collect_tree_pids(&mut self) -> HashSet<u32> {
        self.sys.refresh_processes(ProcessesToUpdate::All);
        let mut tree = HashSet::new();
        tree.insert(self.root_pid);

        let mut added = true;
        while added {
            added = false;
            for (pid, proc_info) in self.sys.processes() {
                let p_u32 = pid.as_u32();
                if !tree.contains(&p_u32) {
                    if let Some(parent) = proc_info.parent() {
                        if tree.contains(&parent.as_u32()) {
                            tree.insert(p_u32);
                            added = true;
                        }
                    }
                }
            }
        }
        tree
    }

    pub fn sample(&mut self) -> MemoryStats {
        let tree = self.collect_tree_pids();
        let mut host_bytes = 0u64;
        let mut child_bytes = 0u64;

        for &pid_u32 in &tree {
            if let Some(proc_info) = self.sys.process(Pid::from_u32(pid_u32)) {
                let mem = proc_info.memory();
                if pid_u32 == self.root_pid {
                    host_bytes += mem;
                } else {
                    child_bytes += mem;
                }
            }
        }

        let host_mb = (host_bytes as f64) / (1024.0 * 1024.0);
        let child_mb = (child_bytes as f64) / (1024.0 * 1024.0);
        let total_mb = host_mb + child_mb;

        MemoryStats {
            host_ram_mb: (host_mb * 10.0).round() / 10.0,
            webview_ram_mb: (child_mb * 10.0).round() / 10.0,
            total_ram_mb: (total_mb * 10.0).round() / 10.0,
            process_count: tree.len(),
        }
    }

    pub fn trim_working_set(&mut self) -> (f64, f64) {
        let before = self.sample().total_ram_mb;
        let tree = self.collect_tree_pids();

        #[cfg(target_os = "windows")]
        unsafe {
            let current = GetCurrentProcess();
            let _ = K32EmptyWorkingSet(current);
            let _ = SetProcessWorkingSetSize(current, usize::MAX, usize::MAX);

            const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
            const PROCESS_SET_QUOTA: u32 = 0x0100;

            for &pid_u32 in &tree {
                if pid_u32 == self.root_pid {
                    continue;
                }
                let handle = OpenProcess(
                    PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA,
                    0,
                    pid_u32,
                );
                if !handle.is_null() {
                    let _ = K32EmptyWorkingSet(handle);
                    let _ = SetProcessWorkingSetSize(handle, usize::MAX, usize::MAX);
                    let _ = CloseHandle(handle);
                }
            }
        }

        let after = self.sample().total_ram_mb;
        let freed = (before - after).max(0.0);
        ((freed * 10.0).round() / 10.0, after)
    }
}
