//! The Kitty window attaches to a persistent PTY. Closing the window
//! disconnects the display, leaving the bridge, drafts and tray running.

use std::fs::{self, File, TryLockError};
use std::io::{self, Write};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const APP_ID: &str = "local.whatstui.Chat";
const SESSION: &str = "WHATSTUI_DESKTOP_SESSION";

pub fn managed() -> bool {
    std::env::var_os(SESSION).is_some()
}

fn socket() -> PathBuf {
    crate::ipc::dir().join("terminal.sock")
}

fn window_lock() -> PathBuf {
    crate::ipc::dir().join("terminal.lock")
}

/// dtach sets the socket's owner-execute bit while a client is attached.
/// The lock file identifies each Kitty attachment, even at the same size.
pub fn attached_terminal() -> Option<u32> {
    let mode = fs::metadata(socket()).ok()?.permissions().mode();
    if mode & 0o100 == 0 {
        return None;
    }
    let pid: u32 = fs::read_to_string(window_lock()).ok()?.trim().parse().ok()?;
    // A window that crashed leaves its pid behind; only a live process counts.
    std::path::Path::new(&format!("/proc/{pid}")).exists().then_some(pid)
}

/// The installed binary. After a package upgrade the running session's
/// /proc/self/exe reads "<path> (deleted)"; the new binary is at the same path.
fn current_exe() -> io::Result<std::path::PathBuf> {
    let exe = std::env::current_exe()?;
    Ok(match exe.to_str().and_then(|s| s.strip_suffix(" (deleted)")) {
        Some(path) => path.into(),
        None => exe,
    })
}

/// Launcher entry point. There is only one WhatsTUI session.
pub fn open(background: bool) -> io::Result<()> {
    if crate::ipc::running() {
        if !background {
            crate::ipc::send(&serde_json::json!({ "cmd": "focus" }))?;
        }
    } else if background {
        start_hidden()?;
    } else {
        launch_window()?;
    }
    Ok(())
}

fn start_hidden() -> io::Result<()> {
    let Some(_lock) = lock_terminal()? else { return Ok(()) };
    let path = socket();
    if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_socket()) {
        match UnixStream::connect(&path) {
            Ok(_) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => fs::remove_file(&path)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    let status = Command::new("dtach")
        .env(SESSION, "1")
        .env("WHATSTUI_WINDOW_CLASS", APP_ID)
        .env("TERM", "xterm-kitty")
        .env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .env_remove("TERM_PROGRAM")
        .arg("-n")
        .arg(path)
        .args(["-E", "-z", "-r", "winch"])
        .arg(current_exe()?)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("dtach exited with {status}")));
    }
    Ok(())
}

fn launch_window() -> io::Result<()> {
    let mut child = Command::new("kitty")
        .env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .env_remove("TERM_PROGRAM")
        .env_remove("TERM_PROGRAM_VERSION")
        .env("WHATSTUI_WINDOW_CLASS", APP_ID)
        .args(["--app-id", APP_ID, "--title", "WhatsTUI", "--session", "none", "--"])
        .arg(current_exe()?)
        .arg("--desktop-terminal")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Runs in Kitty and holds the lock for the lifetime of the window client.
/// The PTY server does not inherit it, so a window can always reattach.
pub fn attach() -> io::Result<i32> {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(io::Error::other("the desktop client needs a terminal"));
    }
    let Some(mut lock) = lock_terminal()? else {
        window_action("window-focus");
        return Ok(0);
    };
    lock.set_len(0)?;
    writeln!(lock, "{}", std::process::id())?;

    let exe = current_exe()?;
    match Command::new("dtach")
        .env(SESSION, "1")
        .arg("-A")
        .arg(socket())
        .args(["-E", "-z", "-r", "winch"])
        .arg(&exe)
        .status()
    {
        Ok(status) => Ok(status.code().unwrap_or(1)),
        // Source builds can still use the regular, non-persistent launcher.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            drop(lock);
            Err(Command::new(exe).exec())
        }
        Err(e) => Err(e),
    }
}

fn lock_terminal() -> io::Result<Option<File>> {
    crate::ipc::make_dir()?;
    let lock = File::options().create(true).truncate(false).write(true).open(window_lock())?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn focus() {
    std::thread::spawn(|| {
        if !window_action("window-focus") && managed() && attached_terminal().is_none() {
            let _ = launch_window();
        }
    });
}

pub fn toggle_window() {
    if attached_terminal().is_some() {
        window_action("window-close");
    } else {
        focus();
    }
}

fn window_action(action: &str) -> bool {
    if std::env::var_os("UMBRIEL_SOCKET").is_none() {
        return false;
    }
    let Ok(output) = Command::new("umbriel").args(["windows", "--json"]).output() else { return false };
    let Ok(windows) = serde_json::from_slice::<Vec<serde_json::Value>>(&output.stdout) else { return false };
    let Some(id) = windows.iter()
        .find(|window| window["app_id"] == APP_ID)
        .and_then(|window| window["id"].as_str()) else { return false };
    Command::new("umbriel").args(["msg", action, id])
        .output().is_ok_and(|output| output.status.success())
}

pub fn notify(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["--app-name=WhatsTUI", "--icon", APP_ID, "--", title, body])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        // Reap it off the event worker so a slow notification daemon never blocks it.
        .map(|mut child| std::thread::spawn(move || child.wait()));
}
