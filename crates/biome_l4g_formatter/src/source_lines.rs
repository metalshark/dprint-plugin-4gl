//! The physical lines of the source text, for any line ending (`\n`, `\r\n` or a lone `\r`): splitting a range into
//! lines, and what stands above or before an offset on its line.

/// The lines of a text.
pub(crate) fn split_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = text;
    while let Some(end) = rest.find(['\n', '\r']) {
        lines.push(rest[..end].to_string());
        let ending = if rest[end..].starts_with("\r\n") {
            2
        } else {
            1
        };
        rest = &rest[end + ending..];
    }
    lines.push(rest.to_string());
    lines
}

/// The start of the physical line that holds `off`.
pub(crate) fn line_start_of(source: &str, off: usize) -> usize {
    source[..off].rfind(['\n', '\r']).map_or(0, |i| i + 1)
}

/// Whether only white space (or a byte-order mark) precedes the offset `off` on its line.
pub(crate) fn starts_line(source: &str, off: usize) -> bool {
    source[line_start_of(source, off)..off]
        .trim_start_matches('\u{feff}')
        .trim()
        .is_empty()
}

/// The number of blank lines (lines of white space only) right above the line that holds `offset`.
pub(crate) fn blank_lines_above(source: &str, offset: usize) -> usize {
    let mut start = line_start_of(source, offset);
    let mut blanks = 0;
    while start > 0 {
        let before = &source[..start];
        // The line above ends just before `start`: two bytes for `\r\n`, else one.
        let end = start - if before.ends_with("\r\n") { 2 } else { 1 };
        let line_start = line_start_of(source, end);
        if !source[line_start..end].trim().is_empty() {
            break;
        }
        blanks += 1;
        start = line_start;
    }
    blanks
}
