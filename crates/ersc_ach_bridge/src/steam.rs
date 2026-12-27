use std::ffi::{c_char, c_void, CString, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

type HModule = *mut c_void;
type FarProc = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> HModule;
    fn FreeLibrary(h_lib_module: HModule) -> i32;
    fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> FarProc;
    fn GetLastError() -> u32;
}

type FnInit = unsafe extern "C" fn() -> bool;
type FnShutdown = unsafe extern "C" fn();
type FnRunCallbacks = unsafe extern "C" fn();
type FnUserStats = unsafe extern "C" fn() -> *mut c_void;
type FnRequestCurrentStats = unsafe extern "C" fn(*mut c_void) -> bool;
type FnSetAchievement = unsafe extern "C" fn(*mut c_void, *const c_char) -> bool;
type FnStoreStats = unsafe extern "C" fn(*mut c_void) -> bool;

/// Dynamic wrapper around the genuine `steam_api64.dll` flat C exports.
pub struct SteamApi {
    module: HModule,
    initialized: bool,
    fn_shutdown: FnShutdown,
    fn_run_callbacks: FnRunCallbacks,
    fn_user_stats: FnUserStats,
    fn_request_current_stats: FnRequestCurrentStats,
    fn_set_achievement: FnSetAchievement,
    fn_store_stats: FnStoreStats,
}

impl SteamApi {
    /// Load `steam_api64.dll` from `dll_path`, verify exports, and initialize for `app_id`.
    pub fn init(dll_path: &Path, app_id: u32) -> Result<Self, String> {
        // Set SteamAppId / SteamGameId so SteamAPI_Init binds to the intended AppID.
        std::env::set_var("SteamAppId", app_id.to_string());
        std::env::set_var("SteamGameId", app_id.to_string());

        let wide: Vec<u16> = OsStr::new(dll_path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        if module.is_null() {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "LoadLibraryW({}) failed (Win32 error {err})",
                dll_path.display()
            ));
        }

        let load = |name: &str| -> Result<FarProc, String> {
            let c_name = CString::new(name).map_err(|_| name.to_string())?;
            let proc = unsafe { GetProcAddress(module, c_name.as_ptr()) };
            if proc.is_null() {
                return Err(format!("Missing export in steam_api64.dll: {name}"));
            }
            Ok(proc)
        };

        let result = (|| {
            let fn_init: FnInit = unsafe { std::mem::transmute(load("SteamAPI_Init")?) };
            let fn_shutdown: FnShutdown =
                unsafe { std::mem::transmute(load("SteamAPI_Shutdown")?) };
            let fn_run_callbacks: FnRunCallbacks =
                unsafe { std::mem::transmute(load("SteamAPI_RunCallbacks")?) };
            let fn_user_stats: FnUserStats =
                unsafe { std::mem::transmute(load("SteamAPI_SteamUserStats_v012")?) };
            let fn_request_current_stats: FnRequestCurrentStats = unsafe {
                std::mem::transmute(load("SteamAPI_ISteamUserStats_RequestCurrentStats")?)
            };
            let fn_set_achievement: FnSetAchievement =
                unsafe { std::mem::transmute(load("SteamAPI_ISteamUserStats_SetAchievement")?) };
            let fn_store_stats: FnStoreStats =
                unsafe { std::mem::transmute(load("SteamAPI_ISteamUserStats_StoreStats")?) };

            if unsafe { !fn_init() } {
                return Err(format!(
                    "SteamAPI_Init() returned false for AppID {app_id}. Make sure Steam is running and owns AppID {app_id}."
                ));
            }

            let stats = unsafe { fn_user_stats() };
            if stats.is_null() {
                unsafe { fn_shutdown() };
                return Err("SteamAPI_SteamUserStats_v012() returned NULL.".to_string());
            }
            unsafe {
                let _ = fn_request_current_stats(stats);
            }

            Ok(Self {
                module,
                initialized: true,
                fn_shutdown,
                fn_run_callbacks,
                fn_user_stats,
                fn_request_current_stats,
                fn_set_achievement,
                fn_store_stats,
            })
        })();

        if result.is_err() {
            unsafe {
                FreeLibrary(module);
            }
        }
        result
    }

    pub fn run_callbacks(&self) {
        unsafe {
            (self.fn_run_callbacks)();
        }
    }

    pub fn store_stats(&self) -> Result<(), String> {
        let stats = unsafe { (self.fn_user_stats)() };
        if stats.is_null() {
            return Err("SteamAPI_SteamUserStats_v012() returned NULL.".to_string());
        }
        let stored = unsafe { (self.fn_store_stats)(stats) };
        if !stored {
            return Err("StoreStats() returned false.".to_string());
        }
        Ok(())
    }

    pub fn unlock_achievement(&self, id: &str) -> Result<(), String> {
        let stats = unsafe { (self.fn_user_stats)() };
        if stats.is_null() {
            return Err("SteamAPI_SteamUserStats_v012() returned NULL.".to_string());
        }
        let c_id = CString::new(id).map_err(|_| "Achievement ID contains NUL byte".to_string())?;
        let ok = unsafe { (self.fn_set_achievement)(stats, c_id.as_ptr()) };
        if !ok {
            return Err(format!("SetAchievement('{id}') returned false."));
        }
        let stored = unsafe { (self.fn_store_stats)(stats) };
        if !stored {
            return Err(format!("StoreStats() returned false after '{id}'."));
        }
        unsafe {
            let _ = (self.fn_request_current_stats)(stats);
        }
        Ok(())
    }
}

impl Drop for SteamApi {
    fn drop(&mut self) {
        if self.initialized {
            unsafe {
                (self.fn_shutdown)();
            }
            self.initialized = false;
        }
        if !self.module.is_null() {
            unsafe {
                FreeLibrary(self.module);
            }
            self.module = std::ptr::null_mut();
        }
    }
}
