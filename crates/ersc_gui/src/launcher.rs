use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct FileCheck {
    pub label: &'static str,
    pub relative_path: &'static str,
    pub exists: bool,
    pub size_bytes: Option<u64>,
    pub required: bool,
}

/// Checks Seamless Co-op mod files inside the selected root directory.
pub fn check_mod_files(root: &Path) -> Vec<FileCheck> {
    let specs = [
        ("Launcher", "ersc_launcher.exe", true),
        ("Mod Library", "SeamlessCoop/ersc.dll", true),
        ("Mod Settings", "SeamlessCoop/ersc_settings.ini", true),
        (
            "Crashpad Handler",
            "SeamlessCoop/crashpad/crashpad_handler.exe",
            false,
        ),
        (
            "English Locale",
            "SeamlessCoop/locale/english.json",
            false,
        ),
        ("Game Executable", "eldenring.exe", false),
    ];

    specs
        .into_iter()
        .map(|(label, rel, required)| {
            let full = root.join(rel);
            let meta = fs::metadata(&full).ok();
            FileCheck {
                label,
                relative_path: rel,
                exists: meta.as_ref().map(|m| m.is_file()).unwrap_or(false),
                size_bytes: meta.map(|m| m.len()),
                required,
            }
        })
        .collect()
}

/// Attempt to locate a Seamless Co-op folder automatically.
pub fn detect_default_mod_dir() -> PathBuf {
    let mut candidates = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(PathBuf::from(profile).join("Downloads").join("Helpfull"));
    }

    for candidate in &candidates {
        if candidate.join("ersc_launcher.exe").is_file()
            || candidate.join("SeamlessCoop").join("ersc.dll").is_file()
        {
            return candidate.clone();
        }
    }

    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Spawn `ersc_launcher.exe` with the directory containing `eldenring.exe` as its working directory.
pub fn launch_ersc(mod_dir: &Path, game_dir: &Path) -> io::Result<PathBuf> {
    let work_dir = if !game_dir.as_os_str().is_empty() && game_dir.join("eldenring.exe").is_file() {
        game_dir
    } else if mod_dir.join("eldenring.exe").is_file() {
        mod_dir
    } else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "eldenring.exe not found in Game Directory or Mod Directory. Select your ELDEN RING\\Game folder first.",
        ));
    };

    let launcher = if work_dir.join("ersc_launcher.exe").is_file() {
        work_dir.join("ersc_launcher.exe")
    } else if mod_dir.join("ersc_launcher.exe").is_file() {
        mod_dir.join("ersc_launcher.exe")
    } else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("ersc_launcher.exe not found in {} or {}", work_dir.display(), mod_dir.display()),
        ));
    };

    if !work_dir.join("SeamlessCoop").join("ersc.dll").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "SeamlessCoop\\ersc.dll not found in {}. Use the Mod Files tab to install it first.",
                work_dir.display()
            ),
        ));
    }

    Command::new(&launcher)
        .arg("--game-dir")
        .arg(work_dir)
        .arg("--spacewar")
        .current_dir(work_dir)
        .spawn()?;
    Ok(work_dir.to_path_buf())
}

/// Launch plain vanilla Elden Ring natively through Steam (AppID 1245620).
/// Removes any leftover `steam_appid.txt` so Steam does not boot into AppID 480.
pub fn launch_vanilla(mod_dir: &Path, game_dir: &Path) -> io::Result<PathBuf> {
    let work_dir = if !game_dir.as_os_str().is_empty() && game_dir.join("eldenring.exe").is_file() {
        game_dir
    } else if mod_dir.join("eldenring.exe").is_file() {
        mod_dir
    } else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "eldenring.exe not found in Game Directory or Mod Directory. Select your ELDEN RING\\Game folder first.",
        ));
    };

    let appid_file = work_dir.join("steam_appid.txt");
    if appid_file.is_file() {
        let _ = fs::remove_file(&appid_file);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        Command::new("cmd")
            .args(["/C", "start", "", "steam://rungameid/1245620"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
    }

    #[cfg(not(windows))]
    {
        let _ = work_dir;
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Vanilla Steam launch is only supported on Windows.",
        ));
    }

    Ok(work_dir.to_path_buf())
}

/// Find `sinvenus_coop.dll` next to the game, mod folder, or GUI executable.
pub fn find_ach_hook_dll(mod_dir: &Path, game_dir: &Path) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("sinvenus_coop.dll"));
        }
    }
    if !game_dir.as_os_str().is_empty() {
        candidates.push(game_dir.join("sinvenus_coop.dll"));
    }
    candidates.push(mod_dir.join("sinvenus_coop.dll"));
    candidates.into_iter().find(|p| p.is_file())
}

/// Spawn a background thread that waits for `eldenring.exe` to start and loads
/// `sinvenus_coop.dll` so achievement events are forwarded to the bridge pipe.
#[cfg(windows)]
pub fn spawn_ach_hook_injector(dll_path: PathBuf, log_dir: PathBuf, pipe_name: String) {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;
    const PROCESS_ALL_ACCESS: u32 = 0x001F_FFFF;
    const MEM_COMMIT_RESERVE: u32 = 0x0000_3000;
    const PAGE_READWRITE: u32 = 0x04;
    const MEM_RELEASE: u32 = 0x8000;
    const INFINITE: u32 = 0xFFFF_FFFF;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut c_void;
        fn Process32FirstW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut c_void;
        fn VirtualAllocEx(
            h_process: *mut c_void,
            lp_address: *mut c_void,
            dw_size: usize,
            fl_allocation_type: u32,
            fl_protect: u32,
        ) -> *mut c_void;
        fn VirtualFreeEx(
            h_process: *mut c_void,
            lp_address: *mut c_void,
            dw_size: usize,
            dw_free_type: u32,
        ) -> i32;
        fn WriteProcessMemory(
            h_process: *mut c_void,
            lp_base_address: *mut c_void,
            lp_buffer: *const c_void,
            n_size: usize,
            lp_number_of_bytes_written: *mut usize,
        ) -> i32;
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const i8) -> *mut c_void;
        fn CreateRemoteThread(
            h_process: *mut c_void,
            lp_thread_attributes: *mut c_void,
            dw_stack_size: usize,
            lp_start_address: *mut c_void,
            lp_parameter: *mut c_void,
            dw_creation_flags: u32,
            lp_thread_id: *mut u32,
        ) -> *mut c_void;
        fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    fn log_hook(log_dir: &Path, msg: &str) {
        let sc = log_dir.join("SeamlessCoop");
        let _ = fs::create_dir_all(&sc);
        let p = sc.join("ersc_ach_bridge.log");
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
            use std::io::Write;
            let _ = writeln!(f, "[hook-loader] {msg}");
        }
    }

    fn find_elden_ring_pid() -> Option<u32> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap.is_null() {
                return None;
            }
            let mut entry = ProcessEntry32W {
                dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                cnt_threads: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0u16; 260],
            };
            let mut found = None;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let len = entry
                        .sz_exe_file
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.sz_exe_file.len());
                    let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                    if name.eq_ignore_ascii_case("eldenring.exe") {
                        found = Some(entry.th32_process_id);
                        break;
                    }
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
            found
        }
    }

    std::thread::spawn(move || {
        let mut target_pid = None;
        for _ in 0..60 {
            if let Some(pid) = find_elden_ring_pid() {
                target_pid = Some(pid);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }

        let Some(pid) = target_pid else {
            log_hook(&log_dir, "Timed out waiting for eldenring.exe.");
            return;
        };

        // Give the game a brief moment to initialize before loading the achievement hook.
        std::thread::sleep(std::time::Duration::from_millis(1500));

        let wide_path: Vec<u16> = OsStr::new(&dll_path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let byte_len = wide_path.len() * 2;

        unsafe {
            let h_proc = OpenProcess(PROCESS_ALL_ACCESS, 0, pid);
            if h_proc.is_null() {
                log_hook(&log_dir, "OpenProcess failed for eldenring.exe.");
                return;
            }

            let remote_mem = VirtualAllocEx(
                h_proc,
                ptr::null_mut(),
                byte_len,
                MEM_COMMIT_RESERVE,
                PAGE_READWRITE,
            );
            if remote_mem.is_null() {
                log_hook(&log_dir, "VirtualAllocEx failed.");
                CloseHandle(h_proc);
                return;
            }

            let mut written = 0usize;
            if WriteProcessMemory(
                h_proc,
                remote_mem,
                wide_path.as_ptr() as *const c_void,
                byte_len,
                &mut written,
            ) == 0
            {
                log_hook(&log_dir, "WriteProcessMemory failed.");
                VirtualFreeEx(h_proc, remote_mem, 0, MEM_RELEASE);
                CloseHandle(h_proc);
                return;
            }

            let k32_name: Vec<u16> = OsStr::new("kernel32.dll")
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let h_k32 = GetModuleHandleW(k32_name.as_ptr());
            let load_lib = GetProcAddress(h_k32, b"LoadLibraryW\0".as_ptr() as *const i8);
            if load_lib.is_null() {
                log_hook(&log_dir, "GetProcAddress(LoadLibraryW) failed.");
                VirtualFreeEx(h_proc, remote_mem, 0, MEM_RELEASE);
                CloseHandle(h_proc);
                return;
            }

            let h_thread = CreateRemoteThread(
                h_proc,
                ptr::null_mut(),
                0,
                load_lib,
                remote_mem,
                0,
                ptr::null_mut(),
            );
            if h_thread.is_null() {
                log_hook(&log_dir, "CreateRemoteThread failed.");
            } else {
                WaitForSingleObject(h_thread, INFINITE);
                CloseHandle(h_thread);
                log_hook(
                    &log_dir,
                    &format!("Loaded achievement hook {} into PID {pid}.", dll_path.display()),
                );
            }

            VirtualFreeEx(h_proc, remote_mem, 0, MEM_RELEASE);
            CloseHandle(h_proc);
        }

        // Tell ersc_ach_bridge.exe to watch eldenring.exe's PID and shut down automatically
        // the instant Elden Ring closes (so Steam stops showing "ELDEN RING - Playing").
        let pipe = pipe_name.trim().to_string();
        for _ in 0..20 {
            if let Ok(mut f) = fs::OpenOptions::new().write(true).open(&pipe) {
                use std::io::Write;
                if writeln!(f, "WATCH {pid}").is_ok() {
                    let _ = f.flush();
                    log_hook(&log_dir, &format!("Registered WATCH {pid} with bridge ({pipe})."));
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
}

#[cfg(not(windows))]
pub fn spawn_ach_hook_injector(_dll_path: PathBuf, _log_dir: PathBuf, _pipe_name: String) {}

/// Human-readable file size helper.
pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
