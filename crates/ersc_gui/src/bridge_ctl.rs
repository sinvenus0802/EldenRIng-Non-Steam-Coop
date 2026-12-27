use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const DEFAULT_APP_ID: &str = "1245620";
pub const DEFAULT_PIPE_NAME: &str = r"\\.\pipe\sinvenus_ach_bridge";

/// Controls the companion `ersc_ach_bridge.exe` process from the GUI.
pub struct BridgeController {
    pub app_id: String,
    pub pipe_name: String,
    pub last_output: String,
    pub child: Option<Child>,
}

impl Default for BridgeController {
    fn default() -> Self {
        Self {
            app_id: DEFAULT_APP_ID.to_string(),
            pipe_name: DEFAULT_PIPE_NAME.to_string(),
            last_output: String::new(),
            child: None,
        }
    }
}

impl BridgeController {
    pub fn log_path(mod_dir: &Path) -> PathBuf {
        mod_dir.join("SeamlessCoop").join("ersc_ach_bridge.log")
    }

    pub fn find_bridge_exe(mod_dir: &Path) -> Option<PathBuf> {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("ersc_ach_bridge.exe"));
            }
        }
        candidates.push(mod_dir.join("ersc_ach_bridge.exe"));
        candidates.push(
            PathBuf::from("target")
                .join("release")
                .join("ersc_ach_bridge.exe"),
        );
        candidates.push(
            PathBuf::from("target")
                .join("debug")
                .join("ersc_ach_bridge.exe"),
        );

        candidates.into_iter().find(|p| p.is_file())
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(None) => return true,
                Ok(Some(_)) | Err(_) => {
                    self.child = None;
                }
            }
        }
        false
    }

    pub fn start(&mut self, mod_dir: &Path) -> Result<(), String> {
        if self.is_running() {
            return Err("Bridge is already running.".to_string());
        }
        let exe = Self::find_bridge_exe(mod_dir).ok_or_else(|| {
            "ersc_ach_bridge.exe not found. Place it next to ersc-gui.exe or in your mod folder."
                .to_string()
        })?;
        let app_id: u32 = self
            .app_id
            .trim()
            .parse()
            .map_err(|_| "AppID must be a positive integer (default: 1245620).".to_string())?;
        let steam_dll = mod_dir.join("steam_api64.dll");
        let log_path = Self::log_path(mod_dir);

        let mut cmd = Command::new(&exe);
        cmd.current_dir(mod_dir)
            .arg("--app-id")
            .arg(app_id.to_string())
            .arg("--pipe")
            .arg(self.pipe_name.trim())
            .arg("--steam-dll")
            .arg(&steam_dll)
            .arg("--log")
            .arg(&log_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start {}: {e}", exe.display()))?;
        self.child = Some(child);
        self.last_output = format!("Started {} (AppID {app_id}).", exe.display());
        Ok(())
    }

    #[allow(dead_code)]
    pub fn stop(&mut self) -> Result<(), String> {
        // Attempt graceful QUIT over the named pipe first.
        let _ = send_pipe_command(self.pipe_name.trim(), "QUIT");

        if let Some(mut child) = self.child.take() {
            std::thread::sleep(std::time::Duration::from_millis(120));
            if let Ok(None) = child.try_wait() {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        self.last_output = "Bridge stopped.".to_string();
        Ok(())
    }

    #[allow(dead_code)]
    pub fn dry_run(&mut self, mod_dir: &Path) -> Result<String, String> {
        let exe = Self::find_bridge_exe(mod_dir)
            .ok_or_else(|| "ersc_ach_bridge.exe not found.".to_string())?;
        let app_id: u32 = self
            .app_id
            .trim()
            .parse()
            .map_err(|_| "AppID must be a positive integer.".to_string())?;
        let steam_dll = mod_dir.join("steam_api64.dll");
        let log_path = Self::log_path(mod_dir);

        let mut cmd = Command::new(&exe);
        cmd.current_dir(mod_dir)
            .arg("--app-id")
            .arg(app_id.to_string())
            .arg("--pipe")
            .arg(self.pipe_name.trim())
            .arg("--steam-dll")
            .arg(&steam_dll)
            .arg("--log")
            .arg(&log_path)
            .arg("--dry-run");

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to run dry-run: {e}"))?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .trim()
        .to_string();
        self.last_output = text.clone();
        Ok(text)
    }

    #[allow(dead_code)]
    pub fn ping(&mut self) -> Result<String, String> {
        let reply = send_pipe_command(self.pipe_name.trim(), "PING")?;
        self.last_output = reply.clone();
        Ok(reply)
    }

    #[allow(dead_code)]
    pub fn read_log_tail(mod_dir: &Path, max_lines: usize) -> String {
        let path = Self::log_path(mod_dir);
        let Ok(content) = fs::read_to_string(&path) else {
            return "No log file yet.".to_string();
        };
        let lines: Vec<&str> = content.lines().collect();
        let start = lines.len().saturating_sub(max_lines);
        lines[start..].join("\n")
    }
}

// Do NOT kill the bridge when the GUI closes — the user may close the launcher
// while Elden Ring is still running and earning achievements.
// A subsequent launch safely reuses the active bridge via ERROR_PIPE_BUSY handling.

fn send_pipe_command(pipe_name: &str, command: &str) -> Result<String, String> {
    let mut pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .open(pipe_name)
        .map_err(|e| format!("Could not connect to {pipe_name}: {e}"))?;

    let payload = format!("{command}\n");
    pipe.write_all(payload.as_bytes())
        .map_err(|e| format!("Write failed: {e}"))?;
    pipe.flush().ok();

    let mut buf = [0u8; 512];
    let n = pipe.read(&mut buf).map_err(|e| format!("Read failed: {e}"))?;
    Ok(String::from_utf8_lossy(&buf[..n]).trim().to_string())
}
