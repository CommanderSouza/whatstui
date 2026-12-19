//! The message box's text as it is laid out and edited: rows broken at
//! words, the caret kept on grapheme boundaries, and moves by grapheme,
//! word, row and line. The caret counts chars into the text, as everything
//! else that touches the box (emoji, mentions, formatting) counts it.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// A row of the box: chars `start..end` of the text. A row the width
/// broke ends where the next one starts; a row a newline broke ends at
/// the newline, which belongs to neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub start: usize,
    pub end: usize,
    /// Broken by the width, not by a newline: its end is the next row's start.
    pub soft: bool,
}

/// The text's graphemes: (char index, grapheme, cells).
fn graphemes(text: &str) -> Vec<(usize, &str, usize)> {
    let mut at = 0;
    text.graphemes(true)
        .map(|g| {
            let i = at;
            at += g.chars().count();
            (i, g, g.width())
        })
        .collect()
}

/// The text broken into rows of at most `width` cells: at the last space
/// that fits, or inside a word longer than a row. A space that doesn't fit
/// stays at the end of its row, past the width, where it isn't drawn.
pub fn layout(text: &str, width: usize) -> Vec<Row> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let (mut start, mut w) = (0, 0);
    // After the last space on the row: where it can break, and the cells up to there.
    let mut brk: Option<(usize, usize)> = None;
    for (i, g, cw) in graphemes(text) {
        if g == "\n" || g == "\r\n" {
            rows.push(Row { start, end: i, soft: false });
            (start, w, brk) = (i + g.chars().count(), 0, None);
            continue;
        }
        if g == " " {
            if w < width {
                w += 1;
                brk = Some((i + 1, w));
            } else {
                rows.push(Row { start, end: i + 1, soft: true });
                (start, w, brk) = (i + 1, 0, None);
            }
            continue;
        }
        if w > 0 && w + cw > width {
            match brk.filter(|&(b, _)| b > start) {
                Some((b, bw)) if w - bw + cw <= width => {
                    rows.push(Row { start, end: b, soft: true });
                    (start, w) = (b, w - bw);
                }
                _ => {
                    rows.push(Row { start, end: i, soft: true });
                    (start, w) = (i, 0);
                }
            }
            brk = None;
        }
        w += cw;
    }
    rows.push(Row { start, end: text.chars().count(), soft: false });
    rows
}

/// The cells `chars[from..to]` of the text take.
fn cells(text: &str, from: usize, to: usize) -> usize {
    graphemes(text).into_iter().filter(|&(i, ..)| i >= from && i < to).map(|(.., w)| w).sum()
}

/// The row the caret is on: a caret where a row the width broke ends shows
/// at the start of the next one.
pub fn row_of(rows: &[Row], caret: usize) -> usize {
    rows.iter().rposition(|r| r.start <= caret).unwrap_or(0)
}

/// Where the caret shows: its row and the cells before it on that row.
pub fn caret_pos(text: &str, rows: &[Row], caret: usize) -> (usize, usize) {
    let r = row_of(rows, caret);
    (r, cells(text, rows[r].start, caret.min(rows[r].end)))
}

/// The caret that shows at `col` cells into `row`, or the nearest before it.
pub fn at_col(text: &str, rows: &[Row], row: usize, col: usize) -> usize {
    let Some(r) = rows.get(row) else { return text.chars().count() };
    // A row the width broke can't take its caret past its last grapheme:
    // that place is the next row's start.
    let mut best = r.start;
    let mut w = 0;
    for (i, g, cw) in graphemes(text) {
        if i < r.start {
            continue;
        }
        if i >= r.end || (r.soft && i + g.chars().count() >= r.end) {
            break;
        }
        if w + cw > col {
            // Nearer to the grapheme's end than to its start: past it.
            if col - w >= cw.div_ceil(2) && cw > 1 {
                best = i + g.chars().count();
            }
            return best;
        }
        w += cw;
        best = i + g.chars().count();
    }
    best
}

/// The caret moved to the nearest grapheme boundary at or before it.
pub fn snap(text: &str, caret: usize) -> usize {
    let mut best = 0;
    for (i, ..) in graphemes(text) {
        if i > caret {
            break;
        }
        best = i;
    }
    if caret >= text.chars().count() {
        text.chars().count()
    } else {
        best
    }
}

/// The grapheme boundary before the caret.
pub fn prev(text: &str, caret: usize) -> usize {
    graphemes(text).into_iter().map(|(i, ..)| i).take_while(|&i| i < caret).last().unwrap_or(0)
}

/// The grapheme boundary after the caret.
pub fn next(text: &str, caret: usize) -> usize {
    graphemes(text).into_iter().map(|(i, g, _)| i + g.chars().count()).find(|&e| e > caret).unwrap_or_else(|| text.chars().count())
}

fn wordy(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The start of this word, or of the one before.
pub fn word_left(text: &str, caret: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = caret.min(chars.len());
    while i > 0 && !wordy(chars[i - 1]) {
        i -= 1;
    }
    while i > 0 && wordy(chars[i - 1]) {
        i -= 1;
    }
    snap(text, i)
}

/// The end of this word, or of the next one.
pub fn word_right(text: &str, caret: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = caret.min(chars.len());
    while i < chars.len() && !wordy(chars[i]) {
        i += 1;
    }
    while i < chars.len() && wordy(chars[i]) {
        i += 1;
    }
    let s = snap(text, i);
    if s < i {
        next(text, s)
    } else {
        s
    }
}

/// Where Ctrl+W deletes from: the spaces before the caret, then the word
/// before them, not past the start of the line.
pub fn word_back(text: &str, caret: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = caret.min(chars.len());
    while i > 0 && chars[i - 1] != '\n' && chars[i - 1].is_whitespace() {
        i -= 1;
    }
    while i > 0 && !chars[i - 1].is_whitespace() {
        i -= 1;
    }
    if i == caret && i > 0 && chars[i - 1] == '\n' {
        i -= 1;
    }
    snap(text, i)
}

/// Home: the start of the caret's row; already there, the start of its
/// line; already there too, the start of the text.
pub fn home(text: &str, rows: &[Row], caret: usize) -> usize {
    let row = rows[row_of(rows, caret)];
    if caret != row.start {
        return row.start;
    }
    let chars: Vec<char> = text.chars().collect();
    let line = chars[..caret.min(chars.len())].iter().rposition(|&c| c == '\n').map_or(0, |i| i + 1);
    if line != caret {
        line
    } else {
        0
    }
}

/// End: the end of the caret's row; already there, the end of its line;
/// already there too, the end of the text.
pub fn end(text: &str, rows: &[Row], caret: usize) -> usize {
    let r = row_of(rows, caret);
    let row = rows[r];
    // A broken row's last place before the break, its trailing space kept.
    let row_end = if row.soft { prev(text, row.end).max(row.start) } else { row.end };
    if caret < row_end {
        return row_end;
    }
    let chars: Vec<char> = text.chars().collect();
    let line = chars.iter().skip(caret).position(|&c| c == '\n').map_or(chars.len(), |i| caret + i);
    if line != caret {
        line
    } else {
        chars.len()
    }
}

/// Up or down `delta` rows, at the column `goal` (kept across moves that
/// pass short rows); None past the first or last row.
pub fn vertical(text: &str, rows: &[Row], caret: usize, delta: isize, goal: usize) -> Option<usize> {
    let target = row_of(rows, caret).checked_add_signed(delta).filter(|&t| t < rows.len())?;
    Some(at_col(text, rows, target, goal))
}

/// Pasted text as the box takes it: one kind of line break, tabs as
/// spaces, and no other control characters (a terminal's escapes, NULs).
pub fn clean(s: &str) -> String {
    s.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\t', "    ")
        .chars()
        .filter(|&c| c == '\n' || !c.is_control())
        .collect()
}

/// Undo and redo for the box: the text and caret before each change, with
/// a run of typed letters kept as one step, as editors do.
#[derive(Default)]
pub struct History {
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
    /// The last change was a letter typed: the next one joins its step.
    typing: bool,
}

/// How many steps back Ctrl+Z goes.
const STEPS: usize = 200;

impl History {
    /// The text changed from `before`; `letter` when by a typed letter.
    pub fn record(&mut self, before: (String, usize), letter: bool) {
        if !(letter && self.typing) {
            self.undo.push(before);
            if self.undo.len() > STEPS {
                self.undo.remove(0);
            }
        }
        self.typing = letter;
        self.redo.clear();
    }

    /// The step before `now`, which becomes the one to redo.
    pub fn undo(&mut self, now: (String, usize)) -> Option<(String, usize)> {
        let back = self.undo.pop()?;
        self.redo.push(now);
        self.typing = false;
        Some(back)
    }

    pub fn redo(&mut self, now: (String, usize)) -> Option<(String, usize)> {
        let fwd = self.redo.pop()?;
        self.undo.push(now);
        self.typing = false;
        Some(fwd)
    }

    pub fn clear(&mut self) {
        *self = History::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts<'a>(text: &'a str, rows: &[Row]) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        rows.iter().map(|r| chars[r.start..r.end].iter().collect()).collect()
    }

    #[test]
    fn breaks_at_words() {
        let t = "the quick brown fox jumps";
        let rows = layout(t, 10);
        assert_eq!(texts(t, &rows), ["the quick ", "brown fox ", "jumps"]);
    }

    #[test]
    fn a_long_word_is_cut() {
        let t = "abcdefghijklmnop qr";
        assert_eq!(texts(t, &layout(t, 6)), ["abcdef", "ghijkl", "mnop ", "qr"]);
    }

    #[test]
    fn newlines_end_rows() {
        let t = "one\n\ntwo";
        let rows = layout(t, 10);
        assert_eq!(texts(t, &rows), ["one", "", "two"]);
        assert!(rows.iter().all(|r| !r.soft));
        assert_eq!(layout("", 5), [Row { start: 0, end: 0, soft: false }]);
        assert_eq!(texts("a\n", &layout("a\n", 5)), ["a", ""]);
    }

    #[test]
    fn rows_cover_every_char_once() {
        let t = "Olá, tudo bem? 👍🏽 Estou testando uma mensagem bem longa,\ncom acentuação: ção, à, é, ü e emojis 👨‍👩‍👧 no meio do texto.";
        for width in 1..40 {
            let rows = layout(t, width);
            let mut joined = String::new();
            for (k, r) in rows.iter().enumerate() {
                joined.extend(t.chars().skip(r.start).take(r.end - r.start));
                if !r.soft && k + 1 < rows.len() {
                    joined.push('\n');
                }
                // No row is drawn past the width but for a space it doesn't show.
                let shown = cells(t, r.start, r.end);
                let trailing = t.chars().nth(r.end.saturating_sub(1)) == Some(' ') && r.soft;
                assert!(shown <= width.max(2) + trailing as usize, "width {width}, row {k}");
            }
            assert_eq!(joined, t, "width {width}");
        }
    }

    #[test]
    fn caret_at_a_soft_break_starts_the_next_row() {
        let t = "the quick brown";
        let rows = layout(t, 10);
        assert_eq!(caret_pos(t, &rows, 10), (1, 0));
        assert_eq!(caret_pos(t, &rows, 9), (0, 9));
        assert_eq!(caret_pos(t, &rows, 15), (1, 5));
        // A full last row: the caret sits right after it, in the box's margin.
        let rows = layout("abcde", 5);
        assert_eq!(caret_pos("abcde", &rows, 5), (0, 5));
    }

    #[test]
    fn caret_steps_over_whole_graphemes() {
        let t = "a👍🏽b👨‍👩‍👧e\u{301}";
        let n = t.chars().count();
        let mut stops = vec![0];
        let mut c = 0;
        while c < n {
            c = next(t, c);
            stops.push(c);
        }
        assert_eq!(stops, [0, 1, 3, 4, 9, 11]);
        let mut back = vec![n];
        let mut c = n;
        while c > 0 {
            c = prev(t, c);
            back.push(c);
        }
        assert_eq!(back, [11, 9, 4, 3, 1, 0]);
        assert_eq!(snap(t, 2), 1);
        assert_eq!(snap(t, 6), 4);
    }

    #[test]
    fn wide_graphemes_take_two_cells() {
        let t = "日本語のテキスト";
        let rows = layout(t, 5);
        assert_eq!(texts(t, &rows), ["日本", "語の", "テキ", "スト"]);
        assert_eq!(caret_pos(t, &rows, 3), (1, 2));
    }

    #[test]
    fn up_and_down_keep_the_column() {
        let t = "first line here\nab\nthird line here";
        let rows = layout(t, 40);
        // From column 10 of the first line, down: the short line's end, then column 10 again.
        let c = vertical(t, &rows, 10, 1, 10).unwrap();
        assert_eq!(c, 18);
        let c = vertical(t, &rows, c, 1, 10).unwrap();
        assert_eq!(c, 29);
        assert_eq!(vertical(t, &rows, c, 1, 10), None);
        assert_eq!(vertical(t, &rows, 3, -1, 3), None);
    }

    #[test]
    fn down_through_soft_rows_stays_on_them() {
        let t = "aaaa bbbb cccc dddd";
        let rows = layout(t, 5);
        assert_eq!(texts(t, &rows), ["aaaa ", "bbbb ", "cccc ", "dddd"]);
        // Column 5 of a broken row is the next row's start: it stops before.
        let c = vertical(t, &rows, 0, 1, 9).unwrap();
        assert_eq!(caret_pos(t, &rows, c).0, 1);
        assert_eq!(c, 9);
    }

    #[test]
    fn home_and_end_go_by_row_then_line_then_text() {
        let t = "one two three\nfour";
        let rows = layout(t, 8);
        assert_eq!(texts(t, &rows), ["one two ", "three", "four"]);
        assert_eq!(home(t, &rows, 11), 8);
        assert_eq!(home(t, &rows, 8), 0);
        assert_eq!(home(t, &rows, 16), 14);
        assert_eq!(home(t, &rows, 14), 0);
        assert_eq!(end(t, &rows, 1), 7);
        assert_eq!(end(t, &rows, 9), 13);
        assert_eq!(end(t, &rows, 13), 18);
    }

    #[test]
    fn words() {
        let t = "fala, você está aí?\nsim";
        assert_eq!(word_left(t, 15), 11);
        assert_eq!(word_left(t, 11), 6);
        assert_eq!(word_right(t, 0), 4);
        assert_eq!(word_right(t, 4), 10);
        assert_eq!(word_back(t, 21), 20);
        assert_eq!(word_back(t, 20), 19);
        assert_eq!(word_back(t, 19), 16);
        assert_eq!(word_back("  ab  ", 6), 2);
    }

    #[test]
    fn typed_letters_undo_together() {
        let mut h = History::default();
        let mut text = String::new();
        for c in "ab cd".chars() {
            let before = (text.clone(), text.chars().count());
            text.push(c);
            h.record(before, c != ' ');
        }
        let back = h.undo((text.clone(), 5)).unwrap();
        assert_eq!(back.0, "ab ");
        let back = h.undo(back).unwrap();
        assert_eq!(back.0, "ab");
        let back = h.undo(back).unwrap();
        assert_eq!(back.0, "");
        assert!(h.undo(back.clone()).is_none());
        let fwd = h.redo(back).unwrap();
        assert_eq!(fwd.0, "ab");
    }

    #[test]
    fn pasted_text_is_cleaned() {
        assert_eq!(clean("a\r\nb\rc\td\u{1b}[0m\0"), "a\nb\nc    d[0m");
    }

    #[test]
    fn a_click_lands_on_the_nearest_place() {
        let t = "olá 日本";
        let rows = layout(t, 20);
        assert_eq!(at_col(t, &rows, 0, 0), 0);
        assert_eq!(at_col(t, &rows, 0, 2), 2);
        assert_eq!(at_col(t, &rows, 0, 5), 5);
        assert_eq!(at_col(t, &rows, 0, 50), 6);
        assert_eq!(at_col(t, &rows, 5, 0), 6);
    }
}
