//! The greens follow the terminal's theme: its green (color 2) is
//! WhatsApp's accent, and the shades of your bubbles are that green over
//! its background. Omarchy's theme is read from its files and followed as
//! it changes; elsewhere the terminal is asked once, at the start. Without
//! either, WhatsApp Web's own greens.
//!
//! A custom `[palette]` or Noctalia's generated Luciole `[colors]` overrides
//! those defaults and is reloaded while the TUI runs.

use ratatui::style::Color;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::RwLock;
use std::time::{Duration, Instant, SystemTime};

/// 0xRRGGBB; NONE until the theme is known.
static GREEN: AtomicU32 = AtomicU32::new(NONE);
static BG: AtomicU32 = AtomicU32::new(NONE);
static FG: AtomicU32 = AtomicU32::new(NONE);
const NONE: u32 = u32::MAX;
const WHITE: u32 = 0xFFFFFF;

fn rgb(c: u32) -> Color {
    Color::Rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// `a` with `t` of `b` over it.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// The theme's green and background, when known.
fn theme() -> Option<(u32, u32)> {
    let (g, bg) = (GREEN.load(Ordering::Relaxed), BG.load(Ordering::Relaxed));
    (g != NONE && bg != NONE).then_some((g, bg))
}

/// A shade from the theme, or WhatsApp Web's own without one.
fn shade(wa: u32, f: impl Fn(u32, u32) -> u32) -> Color {
    rgb(theme().map_or(wa, |(g, bg)| f(g, bg)))
}

/// The accent: names, unread counts, buttons, what's on.
pub fn green() -> Color {
    shade(0x25D366, |g, _| g)
}

/// Behind a message just gone to, as strong as `k` (1 at first, fading to 0).
pub fn glow(k: f32) -> Color {
    let (g, bg) = theme().unwrap_or((0x25D366, 0x161717));
    rgb(mix(bg, g, 0.22 * k.clamp(0.0, 1.0)))
}

/// Behind text selected with the mouse: stronger than your bubbles.
pub fn selection() -> Color {
    shade(0x2A7A5A, |g, bg| mix(bg, g, 0.6))
}

/// Your bubbles.
pub fn bubble_out() -> Color {
    shade(0x144D37, |g, bg| mix(bg, g, 0.3))
}

/// Code and quotes in your bubbles: darker than them.
pub fn code_out() -> Color {
    shade(0x0E3A29, |g, bg| mix(bg, g, 0.2))
}

/// The rule over a business's buttons, in your bubbles.
pub fn rule_out() -> Color {
    shade(0x2B604B, |g, bg| mix(bg, g, 0.42))
}

/// The time and the ticks in your bubbles.
pub fn meta_out() -> Color {
    shade(0xA1B8AF, |g, bg| mix(mix(bg, g, 0.3), hi(), 0.6))
}

/// Links in your bubbles.
pub fn link_out() -> Color {
    shade(0x7FD8A8, |g, _| mix(g, hi(), 0.45))
}

/// A filter chip that's on, and its text.
pub fn chip_on() -> Color {
    shade(0x103529, |g, bg| mix(bg, g, 0.2))
}

pub fn chip_on_text() -> Color {
    shade(0xD9FDD3, |g, _| mix(g, hi(), 0.75))
}

/// The colors of a palette file, 0xRRGGBB each.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Palette {
    pub bg: u32,
    pub bg_alt: u32,
    pub surface: u32,
    pub overlay: u32,
    pub comment: u32,
    pub subtext: u32,
    pub fg: u32,
    pub red: u32,
    pub orange: u32,
    pub yellow: u32,
    pub green: u32,
    pub cyan: u32,
    pub blue: u32,
    pub purple: u32,
    pub pink: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub selected: u32,
}

static PALETTE: RwLock<Option<Palette>> = RwLock::new(None);

fn palette() -> Option<Palette> {
    *PALETTE.read().unwrap()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaletteFormat {
    Custom,
    Noctalia,
}

fn parse_palette(text: &str, format: PaletteFormat) -> Option<Palette> {
    let section = match format {
        PaletteFormat::Custom => "palette",
        PaletteFormat::Noctalia => "colors",
    };
    let mut found = std::collections::HashMap::new();
    let mut table = "";
    for line in text.lines().map(str::trim) {
        if let Some((name, _)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) {
            table = name.trim();
            continue;
        }
        if table != section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let v = v.trim();
        let Some(q) = v.chars().next().filter(|&q| q == '"' || q == '\'') else { continue };
        let Some((h, _)) = v[1..].split_once(q) else { continue };
        if let Some(c) = h.strip_prefix('#').filter(|h| h.chars().all(|c| c.is_ascii_hexdigit())).and_then(hex) {
            found.insert(k.trim().to_string(), c);
        }
    }
    let mut selected = None;
    if format == PaletteFormat::Noctalia {
        let colors = std::mem::take(&mut found);
        for (key, role) in [
            ("bg", "surface"),
            ("fg", "on_surface"),
            ("surface", "surface_container"),
            ("bg_alt", "surface_container_low"),
            ("overlay", "outline_variant"),
            ("comment", "on_surface_variant"),
            ("subtext", "on_surface_variant"),
            ("blue", "primary"),
            ("accent", "primary"),
            ("on_accent", "on_primary"),
            ("red", "error"),
            ("green", "tertiary"),
            ("cyan", "on_primary_container"),
            ("purple", "secondary"),
            ("pink", "on_secondary_container"),
        ] {
            if let Some(&color) = colors.get(role) {
                found.insert(key.to_string(), color);
            }
        }
        selected = colors.get("surface_container_highest").copied();
    }
    let (bg, fg) = (*found.get("bg")?, *found.get("fg")?);
    let get = |k: &str, d: u32| found.get(k).copied().unwrap_or(d);
    let surface = get("surface", mix(bg, fg, 0.1));
    let blue = get("blue", get("accent", mix(bg, fg, 0.5)));
    let comment = get("comment", mix(bg, fg, 0.7));
    Some(Palette {
        bg,
        bg_alt: get("bg_alt", mix(bg, fg, 0.05)),
        surface,
        overlay: get("overlay", mix(bg, fg, 0.45)),
        comment,
        subtext: get("subtext", comment),
        fg,
        red: get("red", 0xD2_3F_55),
        orange: get("orange", 0xD0_7A_2B),
        yellow: get("yellow", 0xB0_8A_20),
        green: get("green", 0x3F_8F_4A),
        cyan: get("cyan", 0x2F_8F_8A),
        blue,
        purple: get("purple", 0x8A_5A_B0),
        pink: get("pink", 0xB0_5A_90),
        accent: get("accent", blue),
        on_accent: get("on_accent", bg),
        selected: selected.unwrap_or(surface),
    })
}

/// With a palette, the terminal's default background, text and cursor are the
/// palette's while whatstui runs (so every cell it leaves unpainted is too).
pub fn apply_terminal() {
    use std::io::Write;
    let Some(p) = palette() else { return };
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b]10;#{:06x}\x1b\\\x1b]11;#{:06x}\x1b\\\x1b]12;#{:06x}\x1b\\", p.fg, p.bg, p.accent);
    let _ = out.flush();
}

/// Back to the terminal's own.
pub fn restore_terminal() {
    use std::io::Write;
    if palette().is_none() {
        return;
    }
    let mut out = std::io::stdout();
    let _ = out.write_all(b"\x1b]110\x1b\\\x1b]111\x1b\\\x1b]112\x1b\\");
    let _ = out.flush();
}

/// Where the shades of the derived colors go to lighten: white on a dark
/// background, the text color on a light one.
fn hi() -> u32 {
    let bg = BG.load(Ordering::Relaxed);
    if bg == NONE {
        return WHITE;
    }
    let lum = 0.299 * ((bg >> 16) & 0xFF) as f32 + 0.587 * ((bg >> 8) & 0xFF) as f32 + 0.114 * (bg & 0xFF) as f32;
    if lum > 127.5 {
        let fg = FG.load(Ordering::Relaxed);
        if fg != NONE {
            fg
        } else {
            0
        }
    } else {
        WHITE
    }
}

/// A color of the palette, or the interface's usual one without a palette.
fn pc(f: impl Fn(&Palette) -> u32, usual: Color) -> Color {
    palette().map_or(usual, |p| rgb(f(&p)))
}

fn dark(c: u32) -> Color {
    rgb(c)
}

// ── The interface's fixed colors (WhatsApp Web's dark theme), now from the palette when there is one.
/// Text.
pub fn text() -> Color {
    pc(|p| p.fg, dark(0xFAFAFA))
}
/// Previews, the time in bubbles that aren't yours.
pub fn meta_in() -> Color {
    pc(|p| p.subtext, dark(0xA7A8A8))
}
/// The bubbles of the others.
pub fn bubble_in() -> Color {
    pc(|p| p.surface, dark(0x242626))
}
/// Monospace and code: a shade off each bubble.
pub fn code_in() -> Color {
    pc(|p| mix(p.surface, p.fg, 0.08), dark(0x333636))
}
/// The blue ticks of what was read.
pub fn read_blue() -> Color {
    pc(|p| p.blue, dark(0x53BDEB))
}
/// A verified business's check.
pub fn check_blue() -> Color {
    pc(|p| p.blue, dark(0x1D9BF0))
}
/// Links in the bubbles of the others.
pub fn link_in() -> Color {
    pc(|p| p.blue, dark(0x53BDEB))
}
/// Day pills and the panels of the pickers.
pub fn day_pill() -> Color {
    pc(|p| p.bg_alt, dark(0x1D1F1F))
}
/// The search and message fields.
pub fn field() -> Color {
    pc(|p| p.surface, dark(0x242626))
}
/// The chat on the cursor.
pub fn selected() -> Color {
    pc(|p| p.selected, dark(0x2E2F2F))
}
/// A message picked.
pub fn picked() -> Color {
    pc(|p| p.selected, dark(0x2E2F2F))
}
/// The rule over a business's buttons, on the bubbles of the others.
pub fn rule_in() -> Color {
    pc(|p| mix(p.surface, p.overlay, 0.5), dark(0x3A3D3E))
}
/// The rule in the emoji panel.
pub fn panel_rule() -> Color {
    pc(|p| mix(p.bg_alt, p.overlay, 0.5), dark(0x2E2F2F))
}
/// WhatsApp's red: a business that's closed, delete.
pub fn closed() -> Color {
    pc(|p| p.red, dark(0xF15C6D))
}
/// Orange.
pub fn orange() -> Color {
    pc(|p| p.orange, dark(0xFF9F1C))
}
/// The play button.
pub fn play() -> Color {
    pc(|p| p.subtext, dark(0xC5CDD1))
}
/// What the pointer is over in a panel.
pub fn hover() -> Color {
    pc(|p| mix(p.surface, p.fg, 0.1), dark(0x3B3D3D))
}
/// A key's cap in the shortcuts and the viewer.
pub fn key() -> Color {
    pc(|p| mix(p.surface, p.fg, 0.1), dark(0x3B3E3E))
}
/// Behind a picture in the viewer.
pub fn backdrop() -> Color {
    pc(|p| p.bg, dark(0x0B0E0F))
}
/// The menus and popups.
pub fn menu_bg() -> Color {
    pc(|p| p.bg_alt, dark(0x233138))
}
/// The row of a menu the pointer is over.
pub fn menu_hover() -> Color {
    pc(|p| mix(p.surface, p.fg, 0.1), dark(0x182229))
}
/// The edge of a card.
pub fn card_edge() -> Color {
    pc(|p| p.overlay, dark(0x555858))
}
/// The ring around a big emoji.
pub fn ring() -> Color {
    pc(|p| p.subtext, dark(0xD1D7DB))
}
/// The account menu's row that's open.
pub fn opened() -> Color {
    pc(|p| p.surface, Color::Indexed(236))
}
/// Dim text: shortcuts, dates, placeholders.
pub fn comment() -> Color {
    pc(|p| p.comment, Color::DarkGray)
}
/// Errors.
pub fn red() -> Color {
    pc(|p| p.red, Color::Red)
}
/// Warnings.
pub fn yellow() -> Color {
    pc(|p| p.yellow, Color::Yellow)
}
/// Text over the accent: the palette's background, or `usual`.
pub fn on_accent(usual: Color) -> Color {
    pc(|p| p.on_accent, usual)
}
/// The colors a group gives its members' names.
pub fn names() -> [Color; 8] {
    match palette() {
        Some(p) => [p.pink, p.blue, p.green, p.purple, p.orange, p.cyan, p.yellow, p.red].map(rgb),
        None => [0xE57A5F, 0x53BDEB, 0xA5B337, 0xE58EE9, 0xF5B041, 0x06CF9C, 0xA791FF, 0xFF728E].map(rgb),
    }
}
/// The attach menu's icons.
pub fn pick_document() -> Color {
    pc(|p| p.purple, dark(0x7F66FF))
}
pub fn pick_media() -> Color {
    pc(|p| p.blue, dark(0x007BFC))
}
pub fn pick_audio() -> Color {
    pc(|p| p.orange, dark(0xFA6533))
}
pub fn pick_none() -> Color {
    Color::Reset
}

fn hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    (s.len() == 6).then(|| u32::from_str_radix(s, 16).ok()).flatten()
}

/// Omarchy's current theme, as its ghostty.conf has it.
fn omarchy_conf() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    [".local/state/omarchy/current/theme/ghostty.conf", ".config/omarchy/current/theme/ghostty.conf"]
        .into_iter()
        .map(|p| home.join(p))
        .find(|p| p.is_file())
}

/// Its green (palette 2) and background; its foreground kept.
fn read_conf(path: &PathBuf) -> Option<(u32, u32)> {
    let text = std::fs::read_to_string(path).ok()?;
    let (mut g, mut bg) = (None, None);
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "background" => bg = hex(v),
            "foreground" => {
                if let Some(c) = hex(v) {
                    FG.store(c, Ordering::Relaxed);
                }
            }
            "palette" => {
                if let Some(c) = v.trim().strip_prefix("2=") {
                    g = hex(c);
                }
            }
            _ => {}
        }
    }
    Some((g?, bg?))
}

fn set(g: u32, bg: u32) {
    GREEN.store(g, Ordering::Relaxed);
    BG.store(bg, Ordering::Relaxed);
}

/// Tracks the active palette file, with Omarchy or terminal colors as the fallback.
pub struct Watch {
    candidates: Vec<(PathBuf, PaletteFormat)>,
    loaded: Option<(PathBuf, SystemTime, u64)>,
    omarchy: Option<(PathBuf, SystemTime)>,
    at: Instant,
}

impl Watch {
    /// At startup, before the input reader starts: load a palette or query the terminal.
    pub fn start() -> Watch {
        let candidates = match std::env::var_os("WHATSTUI_THEME").filter(|p| !p.is_empty()) {
            Some(path) => vec![(PathBuf::from(path), PaletteFormat::Custom)],
            None => vec![
                (crate::bridge::config_dir().join("theme.toml"), PaletteFormat::Custom),
                (crate::bridge::xdg("XDG_CONFIG_HOME", ".config").join("luciole/colors.toml"), PaletteFormat::Noctalia),
            ],
        };
        let mut w = Watch { candidates, loaded: None, omarchy: None, at: Instant::now() };
        w.reload_palette();
        if palette().is_none() && !w.reload_omarchy() {
            if let Some((g, bg, fg)) = ask_terminal() {
                set(g, bg);
                if let Some(fg) = fg {
                    FG.store(fg, Ordering::Relaxed);
                }
            }
        }
        w
    }

    fn reload_palette(&mut self) -> bool {
        for (path, format) in &self.candidates {
            let Ok(metadata) = std::fs::metadata(path) else { continue };
            let Ok(modified) = metadata.modified() else { continue };
            let stamp = (path.clone(), modified, metadata.len());
            if self.loaded.as_ref() == Some(&stamp) {
                return false;
            }
            let Some(next) = std::fs::read_to_string(path).ok().and_then(|text| parse_palette(&text, *format)) else {
                // An in-progress rewrite can leave a partial file. Retry on
                // the next tick, keeping the last good colors in the meantime.
                if self.loaded.as_ref().is_some_and(|(old, ..)| old == path) {
                    return false;
                }
                continue;
            };
            self.loaded = Some(stamp);
            let changed = palette() != Some(next);
            if changed {
                set(next.blue, next.bg);
                FG.store(next.fg, Ordering::Relaxed);
                *PALETTE.write().unwrap() = Some(next);
            }
            return changed;
        }
        false
    }

    fn reload_omarchy(&mut self) -> bool {
        let Some(path) = omarchy_conf() else { return false };
        let Ok(modified) = std::fs::metadata(&path).and_then(|m| m.modified()) else { return false };
        let stamp = (path, modified);
        if self.omarchy.as_ref() == Some(&stamp) {
            return false;
        }
        let Some((g, bg)) = read_conf(&stamp.0) else { return false };
        let changed = theme() != Some((g, bg));
        set(g, bg);
        self.omarchy = Some(stamp);
        changed
    }

    /// Every second, whether the theme changed; true when it did.
    pub fn poll(&mut self) -> bool {
        if self.at.elapsed() < Duration::from_secs(1) {
            return false;
        }
        self.at = Instant::now();
        self.reload_palette() || (palette().is_none() && self.reload_omarchy())
    }
}

/// Asks the terminal for its color 2, its text and background (OSC 4, 10 and 11),
/// then for its attributes (DA1), whose answer every terminal gives: the
/// end of the replies. Read straight off stdin, in raw mode.
fn ask_terminal() -> Option<(u32, u32, Option<u32>)> {
    use std::io::{Read, Write};
    let mut out = std::io::stdout();
    out.write_all(b"\x1b]4;2;?\x1b\\\x1b]10;?\x1b\\\x1b]11;?\x1b\\\x1b[c").ok()?;
    out.flush().ok()?;
    let mut got = Vec::new();
    let end = Instant::now() + Duration::from_millis(300);
    let mut stdin = std::io::stdin();
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let mut pfd = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd, for as long as the call.
        if unsafe { libc::poll(&mut pfd, 1, left.as_millis() as i32) } <= 0 {
            break;
        }
        let mut buf = [0u8; 256];
        let n = stdin.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        got.extend_from_slice(&buf[..n]);
        // DA1's answer: ESC [ ? … c.
        if let Some(i) = find(&got, b"\x1b[?") {
            if got[i..].contains(&b'c') {
                break;
            }
        }
    }
    let text = String::from_utf8_lossy(&got);
    let color = |key: &str| {
        let at = text.find(key)? + key.len();
        let rest = &text[at..];
        let spec: String = rest.chars().take_while(|c| c.is_ascii_hexdigit() || *c == '/').collect();
        let parts: Vec<&str> = spec.split('/').collect();
        if parts.len() != 3 {
            return None;
        }
        // Each channel 1 to 4 hex digits: its top byte.
        let byte = |p: &str| {
            let v = u32::from_str_radix(p, 16).ok()?;
            let bits = 4 * p.len() as u32;
            Some(if bits >= 8 { v >> (bits - 8) } else { v * 0x11 })
        };
        Some((byte(parts[0])? << 16) | (byte(parts[1])? << 8) | byte(parts[2])?)
    };
    Some((color("4;2;rgb:")?, color("11;rgb:")?, color("10;rgb:")))
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_table() {
        let text = "# light\n[palette]\nbg = \"#dcddea\"       # background\nbg_alt = '#d5d7e7'\nfg = \"#292b45\"\nblue = \"#4c59a3\"\naccent = \"#5058b1\"\n\n[other]\nsurface = \"#000000\"\n";
        let p = parse_palette(text, PaletteFormat::Custom).expect("palette");
        assert_eq!((p.bg, p.bg_alt, p.fg, p.blue, p.accent), (0xdcddea, 0xd5d7e7, 0x292b45, 0x4c59a3, 0x5058b1));
        assert_eq!(p.surface, mix(0xdcddea, 0x292b45, 0.1));
    }

    #[test]
    fn palette_outside_table_ignored() {
        assert!(parse_palette("bg = \"#000000\"\nfg = \"#ffffff\"\n", PaletteFormat::Custom).is_none());
    }

    #[test]
    fn palette_needs_bg_and_fg() {
        assert!(parse_palette("[palette]\nbg = \"#000000\"\n", PaletteFormat::Custom).is_none());
    }

    #[test]
    fn noctalia_follows_the_active_colors_table() {
        let text = "[colors]\nsurface = '#e1e2e7'\non_surface = '#3760bf'\n\
            primary = '#2e7de9'\non_primary = '#e1e2e7'\n\
            surface_container = '#d0d5e3'\nsurface_container_highest = '#b6bed4'\n\
            [dark]\nsurface = '#1a1b26'\non_surface = '#c0caf5'\n";
        let p = parse_palette(text, PaletteFormat::Noctalia).expect("active Noctalia colors");
        assert_eq!((p.bg, p.fg, p.blue, p.on_accent), (0xe1e2e7, 0x3760bf, 0x2e7de9, 0xe1e2e7));
        assert_eq!((p.surface, p.selected), (0xd0d5e3, 0xb6bed4));
    }
}
