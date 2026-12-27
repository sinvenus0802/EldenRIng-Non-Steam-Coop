#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logger;
mod pipe;
mod protocol;
mod steam;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use logger::Logger;
use pipe::NamedPipeServer;
use protocol::{parse_command, Command};
use steam::SteamApi;

const DEFAULT_APP_ID: u32 = 1245620;
const DEFAULT_PIPE: &str = r"\\.\pipe\sinvenus_ach_bridge";

const PROCESS_SYNCHRONIZE: u32 = 0x0010_0000;
const WAIT_OBJECT_0: u32 = 0x0000_0000;
const INFINITE: u32 = 0xFFFF_FFFF;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut c_void;
    fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
    fn CloseHandle(h_object: *mut c_void) -> i32;
}

struct Config {
    app_id: u32,
    pipe_name: String,
    steam_dll: PathBuf,
    log_path: Option<PathBuf>,
    parent_pid: Option<u32>,
    dry_run: bool,
}

fn parse_args() -> Result<Option<Config>, String> {
    let mut cfg = Config {
        app_id: DEFAULT_APP_ID,
        pipe_name: DEFAULT_PIPE.to_string(),
        steam_dll: PathBuf::from("steam_api64.dll"),
        log_path: Some(PathBuf::from("SeamlessCoop").join("ersc_ach_bridge.log")),
        parent_pid: None,
        dry_run: false,
    };

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "ersc_ach_bridge — Lightweight Steam Achievement Named-Pipe Bridge\n\
                     \n\
                     OPTIONS:\n\
                       --app-id <ID>      Steam AppID (default: {DEFAULT_APP_ID})\n\
                       --pipe <NAME>      Named pipe path (default: {DEFAULT_PIPE})\n\
                       --steam-dll <PATH> Path to steam_api64.dll (default: steam_api64.dll)\n\
                       --log <PATH>       Log file path (default: SeamlessCoop\\ersc_ach_bridge.log)\n\
                       --parent-pid <PID> Shut down automatically when this PID exits\n\
                       --no-log           Disable file logging\n\
                       --dry-run          Validate Steam API / pipe config and exit\n\
                       --help, -h         Show this help text"
                );
                return Ok(None);
            }
            "--app-id" => {
                let val = args.next().ok_or("--app-id requires a numeric value")?;
                cfg.app_id = val
                    .parse()
                    .map_err(|_| format!("Invalid --app-id value: {val}"))?;
            }
            "--pipe" => {
                cfg.pipe_name = args.next().ok_or("--pipe requires a pipe name")?;
            }
            "--steam-dll" => {
                let val = args.next().ok_or("--steam-dll requires a path")?;
                cfg.steam_dll = PathBuf::from(val);
            }
            "--log" => {
                let val = args.next().ok_or("--log requires a path")?;
                cfg.log_path = Some(PathBuf::from(val));
            }
            "--parent-pid" => {
                let val = args.next().ok_or("--parent-pid requires a numeric PID")?;
                cfg.parent_pid = Some(
                    val.parse()
                        .map_err(|_| format!("Invalid --parent-pid value: {val}"))?,
                );
            }
            "--no-log" => {
                cfg.log_path = None;
            }
            "--dry-run" => {
                cfg.dry_run = true;
            }
            other => {
                return Err(format!("Unknown argument: {other} (try --help)"));
            }
        }
    }

    Ok(Some(cfg))
}

fn spawn_parent_watcher(parent_pid: u32, stop: Arc<AtomicBool>, logger: Arc<Logger>) {
    thread::spawn(move || unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, parent_pid);
        if h.is_null() {
            logger.warn(&format!(
                "Could not open parent PID {parent_pid} for exit watching."
            ));
            return;
        }
        let res = WaitForSingleObject(h, INFINITE);
        CloseHandle(h);
        if res == WAIT_OBJECT_0 {
            logger.info(&format!(
                "Parent PID {parent_pid} exited; shutting down bridge."
            ));
            stop.store(true, Ordering::SeqCst);
        }
    });
}

fn spawn_pipe_worker(
    pipe_name: String,
    tx: mpsc::Sender<String>,
    stop: Arc<AtomicBool>,
    logger: Arc<Logger>,
) {
    thread::spawn(move || {
        let server = match NamedPipeServer::create(&pipe_name) {
            Ok(s) => s,
            Err(e) => {
                if e.contains("Win32 error 231") {
                    logger.info("Another bridge instance already owns the pipe; exiting cleanly.");
                } else {
                    logger.error(&e);
                }
                stop.store(true, Ordering::SeqCst);
                return;
            }
        };

        while !stop.load(Ordering::SeqCst) {
            logger.info("Waiting for client connection on named pipe…");
            if let Err(e) = server.accept() {
                logger.error(&e);
                break;
            }
            if stop.load(Ordering::SeqCst) {
                server.disconnect();
                break;
            }
            logger.info("Client connected to achievement bridge pipe.");

            let mut pending = String::new();
            let mut buf = [0u8; 1024];

            while !stop.load(Ordering::SeqCst) {
                match server.read(&mut buf) {
                    Ok(0) => {
                        logger.info("Client disconnected.");
                        break;
                    }
                    Ok(n) => {
                        let chunk = String::from_utf8_lossy(&buf[..n]);
                        pending.push_str(&chunk);
                        while let Some(pos) = pending.find('\n') {
                            let line = pending[..pos].to_string();
                            pending.drain(..=pos);
                            let trimmed = line.trim();
                            if trimmed.eq_ignore_ascii_case("PING") {
                                let _ = server.write_line("OK PONG");
                            } else if trimmed.eq_ignore_ascii_case("QUIT")
                                || trimmed.eq_ignore_ascii_case("EXIT")
                                || trimmed.eq_ignore_ascii_case("SHUTDOWN")
                            {
                                let _ = server.write_line("OK BYE");
                                let _ = tx.send("QUIT".to_string());
                                stop.store(true, Ordering::SeqCst);
                                break;
                            } else if !trimmed.is_empty() {
                                let _ = tx.send(trimmed.to_string());
                                let _ = server.write_line("OK QUEUED");
                            }
                        }
                    }
                    Err(e) => {
                        logger.error(&e);
                        break;
                    }
                }
            }

            server.disconnect();
        }
    });
}

fn main() {
    let cfg = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return,
        Err(e) => {
            eprintln!("ERROR {e}");
            std::process::exit(2);
        }
    };

    let logger = Arc::new(Logger::new(cfg.log_path.as_deref()));
    logger.info(&format!(
        "Starting ERSC Achievement Bridge (app_id={}, pipe={}, parent_pid={:?}, dry_run={})",
        cfg.app_id, cfg.pipe_name, cfg.parent_pid, cfg.dry_run
    ));

    // Isolate working directory so steam_api64.dll reads OUR steam_appid.txt (e.g. 1245620),
    // never a leftover steam_appid.txt (480) in the game or mod folder.
    let isolated_dir = std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("ersc-ach-bridge"))
        .unwrap_or_else(|| std::env::temp_dir().join("ersc-ach-bridge"));
    let _ = std::fs::create_dir_all(&isolated_dir);
    let _ = std::fs::write(isolated_dir.join("steam_appid.txt"), format!("{}\n", cfg.app_id));
    let _ = std::env::set_current_dir(&isolated_dir);

    let steam = match SteamApi::init(&cfg.steam_dll, cfg.app_id) {
        Ok(api) => {
            logger.info(&format!("SteamAPI_Init() succeeded on AppID {}", cfg.app_id));
            Some(api)
        }
        Err(e) => {
            if cfg.dry_run {
                logger.warn(&format!("Dry-run Steam check failed: {e}"));
                logger.info("Dry-run completed (pipe & CLI valid; Steam unavailable).");
                return;
            }
            logger.error(&e);
            std::process::exit(1);
        }
    };

    if cfg.dry_run {
        logger.info("Dry-run OK.");
        drop(steam);
        return;
    }

    let steam = steam.expect("Steam initialized when not in dry-run");
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<String>();

    if let Some(pid) = cfg.parent_pid {
        spawn_parent_watcher(pid, Arc::clone(&stop), Arc::clone(&logger));
    }

    spawn_pipe_worker(
        cfg.pipe_name.clone(),
        tx,
        Arc::clone(&stop),
        Arc::clone(&logger),
    );

    // Main loop: continuously pump Steam callbacks and process queued pipe commands.
    while !stop.load(Ordering::SeqCst) {
        while let Ok(raw) = rx.try_recv() {
            match parse_command(&raw) {
                Ok(Command::Ping) => {}
                Ok(Command::Quit) => {
                    logger.info("Received QUIT command; shutting down bridge.");
                    stop.store(true, Ordering::SeqCst);
                    break;
                }
                Ok(Command::Achievement(id)) => match steam.unlock_achievement(&id) {
                    Ok(()) => {
                        logger.info(&format!("Forwarded ACH '{id}' to Steam."));
                    }
                    Err(e) => {
                        logger.error(&format!("ACH '{id}' failed: {e}"));
                    }
                },
                Ok(Command::Store) => match steam.store_stats() {
                    Ok(()) => {
                        logger.info("Flushed StoreStats() to Steam.");
                    }
                    Err(e) => {
                        logger.error(&format!("STORE failed: {e}"));
                    }
                },
                Ok(Command::WatchPid(pid)) => {
                    logger.info(&format!("Watching eldenring.exe PID {pid} for exit."));
                    spawn_parent_watcher(pid, Arc::clone(&stop), Arc::clone(&logger));
                }
                Err(e) => {
                    logger.warn(&e.message());
                }
            }
        }
        steam.run_callbacks();
        thread::sleep(Duration::from_millis(50));
    }

    logger.info("ERSC Achievement Bridge stopped cleanly.");
}
