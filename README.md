# WhatsTUI for Noctalia

A lightweight WhatsApp client for the terminal. It links to your phone as
another device (like WhatsApp Web) and shows your chats, groups, pictures,
voice notes and contact details in a terminal UI. This fork follows Noctalia's
palette live and adds square corners while keeping upstream's layout and controls.

![WhatsTUI with the Noctalia palette and square corners](docs/screenshot.png)

The WhatsApp side is a small Go helper built on
[whatsmeow](https://github.com/tulir/whatsmeow), carried inside the
binary; the interface is Rust ([ratatui](https://ratatui.rs)).

The interface is in English by default and can be switched to Brazilian
Portuguese or Spanish in **Settings** (account menu, Alt+S), stored as
`language = pt-BR` or `language = es` in `~/.config/whatstui/config`.

Every text lives in a dictionary, not in the code:
`locales/ui/<code>.tsv` for the interface and `bridge/locales/<code>.tsv`
for the WhatsApp helper. Adding a language is adding those two files (with
their `# name:` line); the build finds them and the settings cycle through
them. Emoji names are optional per language: `src/emoji_<code>.txt` (CLDR)
plus its arm in `src/emoji.rs`; English falls back to the `emojis` crate.

> **Unofficial.** whatstui is not affiliated with, endorsed by or
> connected to WhatsApp or Meta. "WhatsApp" is a trademark of its owner, used
> here only to say what this connects to. Use it at your own risk.

## Promo

![whatstui in 40 seconds: navigation, search, reactions, replies, photos, voice notes and shortcuts](assets/promo.webp)

The full one-minute promo, with sound: [promo.mp4](https://github.com/leonavas/whatstui/raw/master/assets/promo.mp4).

## Requirements

- Linux (x86_64 or aarch64).
- A terminal with an image protocol is recommended for pictures and avatars:
  kitty, ghostty, WezTerm, foot or any sixel terminal. Others fall back to
  half-block images.
- A [Nerd Font](https://www.nerdfonts.com/) for the icons.
- Optional, at run time: `mpv` for voice notes, audio and videos, `ffmpeg`
  for sharper video previews, `wl-paste` or
  `xclip` to paste pictures, `zenity`, `yad` or `kdialog` to pick files.

## Install on Arch or CachyOS

From a clone of this fork:

```sh
mise install
mkdir -p dist
PKGDEST="$PWD/dist" mise exec -- makepkg -D packaging/arch -Cfd
```

Install the `dtach` dependency from the AUR first (`paru -S dtach`).
Install the `whatstui-noctalia` package from `dist/` with `sudo pacman -U`.
Then open **WhatsTUI** from the launcher (Kitty) or run `whatstui` in your terminal.

### Upgrading from whatsapp-tui

The app was renamed whatstui. On first start it moves
`~/.local/share/whatsapp-tui`, `~/.cache/whatsapp-tui` and
`~/.config/whatsapp-tui` to the `whatstui` names, linked session included, so
there's no QR code to scan again. The old binary
(`~/.local/bin/whatsapp-tui`), desktop entry
(`~/.local/share/applications/whatsapp-tui.desktop`) and icons
(`whatsapp-tui.*`) can be removed. The window class is now
`org.omarchy.whatstui`.

### From source

You need Rust (stable) and Go, with CGO and a C compiler (the helper uses
SQLite through cgo). The repository pins Go with [mise](https://mise.jdx.dev):
`mise install`, and the build finds it through `mise exec` when `go` isn't on
your `PATH`.

From this checkout:

```sh
mise exec -- cargo build --release --locked
./target/release/whatstui
```

## Link your phone

The first start shows a QR code: scan it in WhatsApp on your phone, under
**Linked devices**. The session is kept in `~/.local/share/whatstui/`.
Moving from ZapFast? Pair this app separately; it uses its own session and storage.

## Keys

| key | does |
| --- | --- |
| `↑` `↓` / `k` `j`, `g` `G` | move through the chats |
| `Enter` / `→` / `l` | open the chat |
| `Ctrl+N` / `Ctrl+P` | open the next or previous chat |
| `Alt+↓` / `Alt+↑` | open the next or previous chat with unread messages |
| `/`, `Ctrl+K` | search chats, contacts, messages and phone numbers (`Ctrl+K` from anywhere, the message box too) |
| `1` `2` `3` `4` | all chats, unread, favorites, groups |
| `m` | the chat's menu: archive, pin, mark read or unread, mute, favorite, clear, delete |
| `a` `p` `u` `M` `f` `c` `Del` | on the highlighted chat (and in its menu): archive, pin, mark read or unread, mute, favorite, clear, delete (clear and delete ask: the same key again or `Enter` confirms) |
| `Esc` / `←` | out of the archived chats |
| `Esc` | close the open chat (from the message box or the list; a reply or an edit is given up first) |
| `Tab` | between the chat list and the message box |
| `i` | the contact's or group's details |
| `Space` | play or pause the open chat's last audio |
| `v` | open the open chat's last video in the viewer |
| `Space` / `Enter`, `b`, `p`, `o`, `f`, `Esc` / `q` | in the viewer: play or stop the video, save it to your downloads folder, save it and show it in the file manager, open it outside the app, a sticker to or from your favorites, close |
| `PgUp` `PgDn` | scroll the conversation |
| `Ctrl+End` | back to the newest message |
| `Enter` / `Shift+Enter` | send / new line |
| `Ctrl+←` `Ctrl+→`, `Ctrl+W` / `Ctrl+Backspace`, `Ctrl+Delete`, `Ctrl+U` | in the message box: a word left or right, delete the word before or after, delete everything |
| `↑` `↓`, `Home` `End`, `Ctrl+Home` in the message box | up or down a row of a long message (keeping the column); the start or end of the row, pressed again of the line, again of the whole message; the start of the message |
| `Ctrl+Z` / `Ctrl+Y` (`Ctrl+Shift+Z`) | undo / redo in the message box (typed words undo one at a time; `Ctrl+U` and pastes are undone whole) |
| `Backspace` in an empty message box | remove the last attachment |
| `↑` in an empty message box, or in a chat where only admins write | pick a message, starting from the newest; the message box shows what the picked one takes |
| `↑` `↓` / `k` `j` on a picked message | move to the one before or after (the conversation scrolls to keep it on screen; `↓` past the newest goes back to the box) |
| `g` `G` / `Home` `End` on a picked message | to the oldest or newest loaded |
| `Enter`, `Alt+R`, `Ctrl+C`, `i`, `d`, `E`, `R`, `F`, `Del`, `m` on a picked message | open its photo, video, document (in its app) or place (in Maps) or play its audio, reply, copy, its info (yours), save its file to your downloads folder, edit it (yours, within 15 minutes; `Esc` gives up), react, forward, delete, its menu |
| `Esc` / `Tab` on a picked message | back to the message box / to the chat list |
| `Alt+R` | reply to the chat's last message; again, to the one before (`Esc` gives up) |
| `Ctrl+B` / `Ctrl+I` | bold / italic (`Alt+B` / `Alt+I` where the terminal keeps them) |
| `Ctrl+Shift+X` `M` `C` | strikethrough, monospace, code (`Alt+X` `Alt+M` `Alt+C` too) |
| `Ctrl+Shift+9` | make the line a quote, or not |
| `:` | emoji by name |
| `@` in a group | mention someone, or **todos** for everyone (`↑` `↓` pick, `Enter` or `Tab` take it) |
| `Alt+E` / `Alt+A` | the emoji panel / attach files |
| `Ctrl+V` | paste a picture or files |
| `Alt+S` / `,` | your account: pause notifications, profile, settings, shortcuts, disconnect |
| `F1` / `Ctrl+/` / `?` | the keyboard shortcuts (`?` from the chat list) |
| `Ctrl+C` with messages picked or text selected | copy them (one message, its text; more, a line each with time and author) |
| `q`, `Ctrl+C` | quit |

All of them are also in your name › **Atalhos de teclado**, which follows
whether Enter sends.

The message box breaks long messages at words and grows with them up to a
third of the conversation (3 to 12 rows); past that it scrolls, with a bar
at its right edge. A click puts the caret where it lands, and the wheel
over the box moves through a long message. The caret steps over a whole
emoji (with its skin tone) or accented letter at a time.

Your name › **Perfil** changes your name (`n`), your recado (`r`) and your
photo (`f`, through the file chooser; cropped square from the middle) or
removes it (`x`), as WhatsApp Web's profile does; the phone follows.

The mouse works too: click chats, links, audio players, photos and videos (open
them in the viewer; a click outside the picture closes it), a business message's link buttons, the clip
and the smiley in the message box, and your name at the foot of the chat
list; right-click a chat (or click the chevron by its time) for its menu.
Use the wheel over the chat list or conversation to scroll it, and drag the divider to resize the list.

Hovering a message shows a chevron in its corner (a right-click, or `m` on
a picked message, does the same) with its menu: **Responder**, **Copiar**, **Editar** (yours, for 15
minutes), **Reagir**, **Abrir no Maps** (a shared place), **Baixar** (a photo, video, audio, document or sticker, to your downloads folder), **Dados da mensagem**
(yours: when it was delivered, read and played; in a group, by whom, and how
many it hasn't reached yet) and **Apagar**. Responder shows the message over the
message box, with ✕ to give up; what's sent next goes as its reply. Apagar puts a checkbox by each message to pick
more of them (`Esc` leaves, `Enter` or the trash asks, `Ctrl+C` or the copy button copies them); then **Apagar para
mim**, or **Apagar para todos** when every one picked is yours, about two and
a half days old at most, and not in the chat with yourself.

## Photos and videos

Photos and videos show inside their bubbles, as on WhatsApp Web: the
message's thumbnail at once (blurred, as the Web's, till the file is here), the photo itself once it's downloaded (photos on
screen download by themselves; for older ones the phone isn't asked). A click
opens one in the viewer, as WhatsApp Web's: big over the whole window, with
who sent it, when, and its caption. A video (GIFs too, looped and muted)
plays there through `mpv --vo=kitty` in terminals that speak kitty's graphics
protocol (kitty, ghostty); the rest of the screen waits while it plays, and
when it ends its picture stays, to play again. `o` opens it outside the app.
Elsewhere, or with **Tocar vídeos no app** off in the settings, a video opens
in an mpv window, and without mpv in whatever `xdg-open` picks; photos open
in your image viewer in terminals without pictures. With `ffmpeg` installed, a downloaded video's bubble gets a
sharper frame than the thumbnail. Messages from businesses (and from
WhatsApp itself) show their header picture, title, footer and buttons; link
buttons open in the browser.

A shared place shows the small map the phone sent, its name and address; a
click on the map or the name opens it in Google Maps.

Downloads are kept in `~/.cache/whatstui/media/`: what isn't seen in 7
days goes, and over 900 MB the media seen longest ago goes first (it
downloads again when it's wanted).

## Chats

As on WhatsApp Web, pinned chats come first (the last pinned on top, three at
most), and a chat's row shows when it's muted or pinned. Archived chats leave
the list for **Arquivadas** at its top, with how many of them are unread; new
messages keep them there unless the phone is set to unarchive them. The chat
menu archives, pins, marks read or unread, mutes (8 hours, a week or always),
adds to Favorites (the **Favoritas** chip), clears and deletes, and the
change goes to WhatsApp, so your phone and other devices follow; changes made
there show here too. A favorite added here reaches the phone once WhatsApp
has sent this device its favorites (that is, once you have at least one
favorite set on the phone); until then it's kept here only.

A chat opened with unread messages starts at the first of them, under a
"N unread messages" divider, as on the phone.

"Show others when I am typing" in Settings is off by default: while it is
off, nothing about your typing is sent. Turned on, the chat sees "typing…"
while the message box has text (sending it can silence the notifications on
your phone).

A chat read on the phone stops being unread here, with read receipts on or
off, and edits made on the phone change their message here too. Business
chats you haven't saved go by their verified name, as on WhatsApp Web.

Calls show in their chat, centered, and as the chat's last message in the
list: voice or video, and how they went (missed, declined, answered on
another device, or how long they lasted). They're heard live and taken from
the phone's call log, older ones included; only a missed call counts as
unread. This device never rings or answers one.

## Events and scripting

whatstui runs once per session (running it again brings the open one to
the front) and tells other programs what is unread: a snapshot in
`$XDG_RUNTIME_DIR/whatstui/state.json`, an event stream
(`whatstui events`), hooks in `~/.config/whatstui/hooks/`, and
commands such as `whatstui open <chat>` and `whatstui pause 1h`. See
[docs/events.md](docs/events.md).

### Tray and notifications

Open **WhatsTUI** from the desktop launcher or run `whatstui desktop`. Use
`whatstui desktop --background` to start in the tray without opening a window.
Closing its Kitty window keeps the session connected while the tray icon is enabled.
The icon marks unread chats; click it to close or reopen the window. Choose
**Quit** from the tray menu, press `q` from the chat list, or run `whatstui quit`
to disconnect and exit. Running `whatstui` directly in your terminal keeps
the usual foreground behavior.

The desktop launcher also sends desktop notifications for incoming messages.
Muted chats, paused notifications, and messages already visible in the focused
chat are skipped. Turn desktop notifications off under **Alt+S → Settings →
System tray**, or set `desktop_notifications = false` in `~/.config/whatstui/config`.

## Appearance

The TUI automatically reads the active `[colors]` table from Noctalia's generated
`$XDG_CONFIG_HOME/luciole/colors.toml` (`~/.config/luciole/colors.toml` by default).
Enable the Luciole template in Noctalia if this file is missing. Palette changes
appear within about a second of Noctalia writing the file.

Square corners are on by default. Toggle them live under **Alt+S → Settings → Appearance**,
or put `square_corners = false` in `~/.config/whatstui/config` and reopen the app.

A custom `[palette]` in `~/.config/whatstui/theme.toml` takes priority over Noctalia.
Set `WHATSTUI_THEME="$HOME/light.toml"` for a one-run override. Without a palette
file, the usual upstream terminal colors are used.

```
[palette]
bg = "#dcddea"       # background (also the terminal's while whatstui runs)
bg_alt = "#d5d7e7"   # popups
surface = "#cfd2e4"  # selected row, bubbles of the others
overlay = "#777d9a"  # rules and edges
comment = "#414765"  # dates, shortcuts, placeholders
subtext = "#414765"  # previews, time in bubbles
fg = "#292b45"       # text
red = "#a53c59"      # errors, closed
orange = "#992c4b"
yellow = "#755a1d"   # warnings
green = "#39683a"
cyan = "#286966"
blue = "#4c59a3"     # unread counters, your bubbles' tint, links
purple = "#805085"
pink = "#70437a"     # members' names in groups
accent = "#5058b1"   # the terminal's cursor
```

Only `bg` and `fg` are required; the rest default to shades of those. While whatstui runs, the terminal's own background, text and cursor colors are set to the palette (and put back on exit).

## Omarchy plugin

![WhatsApp in the Omarchy bar: badges, the hover preview and the menu](https://raw.githubusercontent.com/leonavas/omarchy-whatsapp-tui/master/preview.png)

On [Omarchy](https://omarchy.org), the
[WhatsApp TUI bar plugin](https://github.com/leonavas/omarchy-whatsapp-tui)
(`leonavas.whatsapp-tui`) runs on whatstui and puts WhatsApp in the bar in
place of the tray icon:

- red and blue badges for unread direct chats and groups (muted chats stay
  quiet);
- a preview of the unread chats and their newest messages on hover, a click
  jumps to the chat;
- desktop notifications for new messages, with the contact's picture;
- whatstui parked in the scratchpad (SUPER+S), a click shows or hides it;
- a right-click menu: Launch on Login, Launch in Foreground, Open in
  Scratchpad, pause notifications.

Install whatstui first (above), then:

```sh
omarchy plugin add https://github.com/leonavas/omarchy-whatsapp-tui.git
omarchy plugin enable leonavas.whatsapp-tui --section right
```

Update it with `omarchy plugin update leonavas.whatsapp-tui`, then
`omarchy restart shell`. With the plugin in the bar, turn whatstui's own
tray icon off in Settings (your name › Configurações), or with `tray = false`
in the config. Remove it with `omarchy plugin remove leonavas.whatsapp-tui`.

## Updates

Rebuild and reinstall the Arch package to update this fork. Its optional
release checker points to the fork's Disroot repository and is off by default.

## License

The fork is distributed under [GPL-3.0-or-later](COPYING). The original
Apache-2.0 grant remains in [LICENSE](LICENSE), with upstream notices in [NOTICE](NOTICE).

## Credits

Thanks to these open source projects:

- [WhatsTUI](https://github.com/leonavas/whatstui) (Apache-2.0): the fork base, including the TUI, shortcuts, mouse controls, WhatsApp bridge, and artwork.
- [Noctalia](https://github.com/noctalia-dev/noctalia) (MIT): the live Luciole palette.
- [dtach](https://github.com/crigler/dtach) (GPL-2.0-or-later): keeps the terminal session alive when its window closes.
