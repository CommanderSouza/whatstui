//! whatstui: a lightweight WhatsApp client for the terminal. The
//! WhatsApp side lives in a Go helper (bridge/, whatsmeow) this binary
//! carries; this side is the TUI, fed by the helper's JSON lines. It also
//! tells other programs what is unread and takes their commands (`events`,
//! `ipc`, `cli`).

#[macro_use]
mod i18n;
mod app;
mod attach;
mod avatar;
mod badge;
mod backend;
mod bigemoji;
mod account;
mod bridge;
mod chatmenu;
mod cli;
mod config;
mod desktop;
mod divider;
mod drafts;
mod editor;
mod emoji;
mod emoji_panel;
mod events;
mod forward;
mod ipc;
mod links;
mod markup;
mod media;
mod mention;
mod msginfo;
mod msgmenu;
mod photo;
mod player;
mod privacy;
mod react;
mod select;
mod ticks;
mod tray;
mod shortcuts;
mod theme;
mod ui;
mod update;
mod video;
mod viewer;

use crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste, EnableFocusChange, EnableMouseCapture,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal::EnterAlternateScreen;
use std::io::IsTerminal;
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub enum Ev {
    Term(event::Event),
    Bridge { generation: u64, event: bridge::Event },
    /// The clipboard read, files picked, drafts loaded: off the UI thread.
    Attach(attach::Ev),
    /// Where the audio playing is.
    Player(player::Ev),
    /// A video's mpv gone.
    Video(video::Ev),
    /// A photo (or a video's picture) read from disk, off the UI thread;
    /// None when it couldn't be.
    Picture(String, Option<image::DynamicImage>),
    /// A command from another process: the CLI, the bar widget, the tray.
    Remote(ipc::Cmd),
    /// A newer release, or how a check or an install went (`update`).
    Update(update::Note),
    /// Your profile photo picked and made ready to send; None when the
    /// chooser was cancelled (`account`).
    MyPhoto(Result<Option<std::path::PathBuf>, String>),
}

/// One cell's size in pixels, from the tty (TIOCGWINSZ), when it reports pixels.
fn cell_px() -> Option<(u16, u16)> {
    let s = crossterm::terminal::window_size().ok()?;
    (s.columns > 0 && s.rows > 0 && s.width > 0 && s.height > 0).then(|| (s.width / s.columns, s.height / s.rows))
}

fn enable_terminal_input() {
    // Kitty's keyboard protocol distinguishes Ctrl+I from Tab and Shift+Enter from Enter.
    let _ = crossterm::execute!(
        std::io::stdout(),
        EnableMouseCapture,
        EnableBracketedPaste,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES),
        EnableFocusChange
    );
}

struct TerminalView {
    term: ratatui::Terminal<backend::Wide>,
    theme: theme::Watch,
    cell: Option<(u16, u16)>,
    cell_at: Instant,
}

impl TerminalView {
    /// Probe the real terminal on the first attachment, before reading events.
    fn start(app: &mut app::App, tx: mpsc::Sender<Ev>) -> Self {
        drop(ratatui::init());
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            theme::restore_terminal();
            hook(info)
        }));
        let term = ratatui::Terminal::new(backend::Wide(ratatui::backend::CrosstermBackend::new(std::io::stdout())))
            .expect("failed to initialize terminal");
        app.picker = ratatui_image::picker::Picker::from_query_stdio()
            .ok()
            .filter(|p| p.protocol_type() != ratatui_image::picker::ProtocolType::Halfblocks);
        let theme = theme::Watch::start();
        theme::apply_terminal();
        enable_terminal_input();
        std::thread::spawn(move || {
            while let Ok(e) = event::read() {
                if tx.send(Ev::Term(e)).is_err() {
                    break;
                }
            }
        });
        Self { term, theme, cell: cell_px(), cell_at: Instant::now() }
    }

    fn reattach(&mut self, app: &mut app::App) {
        let _ = crossterm::execute!(std::io::stdout(), EnterAlternateScreen);
        enable_terminal_input();
        theme::apply_terminal();
        app.recheck_cell = true;
        app.repaint = true;
    }

    fn draw(&mut self, app: &mut app::App) {
        // mpv has the screen while an inline video plays.
        if app.video.covers() {
            return;
        }
        if self.theme.poll() {
            theme::apply_terminal();
            app.repaint = true;
        }
        // A zoom can change the cell pixels without changing rows or columns.
        if std::mem::take(&mut app.recheck_cell) || self.cell_at.elapsed() >= Duration::from_secs(1) {
            self.cell_at = Instant::now();
            let now = cell_px();
            if let Some((w, h)) = now.filter(|_| now != self.cell) {
                self.cell = now;
                app.set_font_size(w, h);
                app.repaint = true;
            }
        }
        if std::mem::take(&mut app.repaint) {
            use std::io::Write;
            let _ = write!(std::io::stdout(), "\x1b_Ga=d,d=A,q=2\x1b\\");
            app.protocols.clear();
            // Clear without querying the cursor while the input thread is reading.
            let _ = self.term.size().and_then(|size| self.term.resize(size.into()));
            let _ = crossterm::execute!(std::io::stdout(), EnableMouseCapture);
            let _ = self.term.hide_cursor();
        }
        let _ = self.term.draw(|frame| ui::draw(frame, app));
        app.after_draw();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-V" | "--version") => return println!("whatstui {}", env!("CARGO_PKG_VERSION")),
        Some("-h" | "--help") => return print!("{}", cli::usage()),
        Some("--desktop-terminal") => match desktop::attach() {
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("whatstui: couldn't attach the desktop window: {e}");
                std::process::exit(1);
            }
        },
        Some("--new-instance") | None => {}
        Some(a) if a.starts_with('-') => {
            eprint!("whatstui: unknown option {a}\n{}", cli::usage());
            std::process::exit(2);
        }
        _ => {}
    }
    if let Err(e) = bridge::migrate() {
        // Before `i18n::init` (the config isn't read yet): English.
        eprintln!("{}", tr!("whatstui: couldn't protect the account data: {e}", e = e));
        std::process::exit(1);
    }
    i18n::init();
    let start = match cli::run(&args) {
        Some(cli::Next::Exit(code)) => std::process::exit(code),
        Some(cli::Next::Start(cmd)) => cmd,
        None if args.is_empty() || args[0] == "--new-instance" => None,
        None => {
            eprint!("{}", cli::usage());
            std::process::exit(2);
        }
    };
    // One already running is brought to the front instead of starting
    // another; this one doesn't even need a terminal for that.
    let new_instance = args.first().map(String::as_str) == Some("--new-instance");
    let server = match if new_instance { None } else { ipc::claim() } {
        Some(ipc::Claim::Owner(s)) => Some(s),
        Some(ipc::Claim::Running) => {
            if let Err(e) = ipc::send(&serde_json::json!({ "cmd": "focus" })) {
                eprintln!("whatstui is already running, but didn't answer: {e}");
                std::process::exit(1);
            }
            if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() && std::env::var_os("UMBRIEL_SOCKET").is_none() {
                eprintln!("whatstui is already open in another window");
            }
            return;
        }
        None => None,
    };
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("whatstui: needs a terminal");
        std::process::exit(1);
    }
    // The one that owns the socket speaks for whatstui; a second one keeps quiet.
    let owner = server.is_some();
    let (tx, rx) = mpsc::channel();
    if let Some(s) = server {
        s.serve(tx.clone());
    }
    update::background(tx.clone());
    if let Some(cmd) = start {
        let _ = tx.send(Ev::Remote(cmd));
    }
    // Only in the first one; the settings turn it on and off as it runs.
    let (tray_tx, mut tray) = (tx.clone(), None::<tray::Tray>);
    let mut app = app::App::new(tx.clone(), None, owner);
    app.starting();

    let desktop_session = desktop::managed();
    let mut attachment = None;
    // dtach marks the socket attached only after the client connects, so
    // the first loop turns can see no window yet; quit only after one left.
    let mut was_attached = false;
    let mut view: Option<TerminalView> = None;
    while !app.quit {
        if desktop_session {
            let current = desktop::attached_terminal();
            if current != attachment {
                attachment = current;
                app.set_focused(false);
                app.video.stop();
                if current.is_some() {
                    if let Some(view) = &mut view {
                        view.reattach(&mut app);
                    }
                }
            }
            was_attached |= attachment.is_some();
            if was_attached && attachment.is_none() && !app.settings.on(config::TRAY) {
                break;
            }
        }
        let visible = !desktop_session || attachment.is_some();
        app.publish();
        // Dropping it takes it off the bar.
        if (owner && app.settings.on(config::TRAY)) != tray.is_some() {
            tray = tray.is_none().then(|| tray::Tray::start(tray_tx.clone()));
        }
        if let Some(t) = &mut tray {
            // A pause dims it, like the widget.
            t.set(if app.paused() { 0 } else { app.attention() });
        }
        if visible {
            let view = view.get_or_insert_with(|| TerminalView::start(&mut app, tx.clone()));
            view.draw(&mut app);
        }
        match rx.recv_timeout(Duration::from_millis(200)) {
            // A history sync arrives in bursts: take all of it before drawing again.
            Ok(ev) => {
                let receiving_input = !desktop_session || desktop::attached_terminal().is_some();
                if !receiving_input {
                    app.set_focused(false);
                }
                for ev in std::iter::once(ev).chain(rx.try_iter()) {
                    if receiving_input || !matches!(ev, Ev::Term(_)) {
                        app.on(ev);
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
        app.tick();
    }

    app.video.shutdown();
    app.save_drafts();
    if view.is_some() {
        let _ = crossterm::execute!(std::io::stdout(), PopKeyboardEnhancementFlags, DisableMouseCapture, DisableBracketedPaste, DisableFocusChange);
        theme::restore_terminal();
        ratatui::restore();
    }
    app.unpublish();
    // Into the installed update: dropping the app stops the bridge; the lock
    // and the socket close with this process image (close-on-exec) and the
    // new one claims them again, in this same terminal.
    if app.account.restart {
        drop(app);
        drop(view);
        let e = update::restart();
        eprintln!("{}", tr!("whatstui: couldn't restart: {e}", e = e));
    }
}
