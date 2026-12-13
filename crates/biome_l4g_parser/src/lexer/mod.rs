//! A lexer for Sage X3 4GL (L4G) which yields `L4gSyntaxKind` tokens.
//!
//! The language is line oriented, so the lexer decides what a line end means: a line end that ends a statement is the
//! token `EOL`, while the line ends of blank lines, comment-only lines and `&` continuations are `NEWLINE` trivia (the
//! `&` itself is `CONTINUATION`), so the parser never sees two `EOL` tokens in a row. The rules for strings,
//! brackets, numbers and the spaced operators are on the functions that lex them.

#[rustfmt::skip]
mod tests;

use biome_l4g_syntax::{L4gSyntaxKind, L4gSyntaxKind::*, T, TextSize};
use biome_parser::diagnostic::ParseDiagnostic;
use biome_parser::lexer::{Lexer, LexerCheckpoint, LexerWithCheckpoint, TokenFlags};
use biome_rowan::SyntaxKind;
use biome_string_case::StrLikeExtension;

#[derive(Debug)]
pub struct L4gLexer<'src> {
    /// Source text
    source: &'src str,

    /// The start byte position in the source text of the next token.
    position: usize,

    /// If the source starts with a Unicode BOM, this is the number of bytes for that token.
    unicode_bom_length: usize,

    /// Byte offset of the current token from the start of the source
    current_start: TextSize,

    /// The kind of the current token
    current_kind: L4gSyntaxKind,

    /// Flags for the current token
    current_flags: TokenFlags,

    /// What the lexer carries from one token to the next.
    state: LexerState,

    /// The state after each token that changed it, with the end of that token, in source order. `LexerCheckpoint` has
    /// no place for the state, so `rewind` restores it from here. No entry means `LexerState::START`.
    state_log: Vec<(u32, LexerState)>,

    diagnostics: Vec<ParseDiagnostic>,
}

impl<'src> Lexer<'src> for L4gLexer<'src> {
    const NEWLINE: Self::Kind = NEWLINE;
    const WHITESPACE: Self::Kind = WHITESPACE;

    type Kind = L4gSyntaxKind;
    type LexContext = ();
    type ReLexContext = ();

    fn source(&self) -> &'src str {
        self.source
    }

    fn current(&self) -> Self::Kind {
        self.current_kind
    }

    fn position(&self) -> usize {
        self.position
    }

    fn current_start(&self) -> TextSize {
        self.current_start
    }

    fn current_flags(&self) -> TokenFlags {
        self.current_flags
    }

    fn push_diagnostic(&mut self, diagnostic: ParseDiagnostic) {
        self.diagnostics.push(diagnostic);
    }

    fn has_unicode_escape(&self) -> bool {
        self.current_flags().has_unicode_escape()
    }

    fn has_preceding_line_break(&self) -> bool {
        self.current_flags().has_preceding_line_break()
    }

    fn next_token(&mut self, _context: Self::LexContext) -> Self::Kind {
        // A line break before this token: the previous token was an `EOL`, or a line end is somewhere in the trivia since
        // the last token. The flag of a trivia token says the same, so it is known from the current token alone.
        let line_break_before = self.line_break_pending();
        // Whitespace before this token: the previous raw token was blanks, or a comment that blanks preceded.
        let whitespace_before = self.current_kind == WHITESPACE
            || (self.current_kind.is_trivia() && self.current_flags.has_preceding_whitespace());
        self.current_start = self.text_position();
        self.current_flags = TokenFlags::empty();

        let kind = match self.current_byte() {
            Some(current) => self.consume_token(current),
            None => EOF,
        };

        self.current_kind = kind;
        self.current_flags.set(
            TokenFlags::PRECEDING_LINE_BREAK,
            line_break_before || kind == NEWLINE,
        );
        self.current_flags
            .set(TokenFlags::PRECEDING_WHITESPACE, whitespace_before);

        if !kind.is_trivia() {
            // The BOM is not part of the code: the first line starts after it.
            self.state.at_statement_start = kind == EOL || kind == UNICODE_BOM;
            self.state.after_continuation = false;
        }
        self.log_state();

        kind
    }

    #[inline]
    fn advance_char_unchecked(&mut self) {
        let c = self.current_char_unchecked();
        self.position += c.len_utf8();
    }

    /// Advances the current position by `n` bytes.
    #[inline]
    fn advance(&mut self, n: usize) {
        self.position += n;
    }

    fn finish(self) -> Vec<ParseDiagnostic> {
        self.diagnostics
    }

    fn rewind(&mut self, checkpoint: LexerCheckpoint<Self::Kind>) {
        let LexerCheckpoint {
            position,
            current_start,
            current_flags,
            current_kind,
            unicode_bom_length,
            diagnostics_pos,
            ..
        } = checkpoint;
        self.position = u32::from(position) as usize;
        self.current_start = current_start;
        self.current_flags = current_flags;
        self.current_kind = current_kind;
        self.unicode_bom_length = unicode_bom_length;
        self.diagnostics.truncate(diagnostics_pos as usize);
        self.restore_state(u32::from(position));
    }
}

/// The cross-token state of the lexer. See `L4gLexer::state_log` for how a rewind restores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LexerState {
    /// `true` while no token other than trivia has been lexed since the start of the file or the last `EOL`.
    at_statement_start: bool,

    /// `true` if the last lexed token that is not whitespace or a comment was a `&`.
    after_continuation: bool,

    /// `true` between a `[` and its `]` (the line has a `]`, checked when the `[` was lexed).
    in_bracket: bool,
}

impl LexerState {
    const START: Self = Self {
        at_statement_start: true,
        after_continuation: false,
        in_bracket: false,
    };
}

impl<'src> LexerWithCheckpoint<'src> for L4gLexer<'src> {
    fn checkpoint(&self) -> LexerCheckpoint<Self::Kind> {
        LexerCheckpoint {
            position: TextSize::from(self.position as u32),
            current_start: self.current_start,
            current_flags: self.current_flags,
            current_kind: self.current_kind,
            after_line_break: self.has_preceding_line_break(),
            after_whitespace: self.current_flags.has_preceding_whitespace(),
            unicode_bom_length: self.unicode_bom_length,
            diagnostics_pos: self.diagnostics.len() as u32,
        }
    }
}

impl<'src> L4gLexer<'src> {
    /// Make a new lexer from a str, this is safe because strs are valid utf8
    pub fn from_str(source: &'src str) -> Self {
        Self {
            source,
            current_kind: TOMBSTONE,
            current_start: TextSize::from(0),
            current_flags: TokenFlags::empty(),
            position: 0,
            diagnostics: vec![],
            unicode_bom_length: 0,
            state: LexerState::START,
            state_log: Vec::new(),
        }
    }

    /// Records the state after the token just lexed, if it changed.
    fn log_state(&mut self) {
        let end = self.position as u32;
        let last = self
            .state_log
            .last()
            .map_or(LexerState::START, |entry| entry.1);
        if self.state == last {
            return;
        }
        // The end-of-file token has no length, so it can share its end with the token before it.
        if self.state_log.last().is_some_and(|entry| entry.0 == end) {
            self.state_log.pop();
        }
        self.state_log.push((end, self.state));
    }

    /// Sets the state to what it was after the token that ended at `position`.
    fn restore_state(&mut self, position: u32) {
        let kept = self.state_log.partition_point(|entry| entry.0 <= position);
        self.state_log.truncate(kept);
        self.state = self
            .state_log
            .last()
            .map_or(LexerState::START, |entry| entry.1);
    }

    /// `true` if a line break lies between the last token that is not trivia and the next token.
    fn line_break_pending(&self) -> bool {
        if self.current_kind.is_trivia() {
            self.current_flags.has_preceding_line_break()
        } else {
            self.current_kind == EOL
        }
    }

    /// Bumps the current byte and creates a lexed token of the passed in kind
    fn consume_byte(&mut self, tok: L4gSyntaxKind) -> L4gSyntaxKind {
        self.advance(1);
        tok
    }

    /// Lexes the next token
    ///
    /// Guaranteed to not be at the end of the file
    fn consume_token(&mut self, current: u8) -> L4gSyntaxKind {
        if self.state.in_bracket {
            return self.consume_in_bracket(current);
        }
        match current {
            b'\n' | b'\r' => self.consume_line_end(),
            b'\t' | b' ' => {
                self.consume_blanks();
                WHITESPACE
            }
            b'#' => self.consume_comment(),
            b'&' => self.consume_ampersand(),
            b'"' | b'\'' => self.consume_string(current),
            b'[' => self.consume_bracket(),
            b'$' => self.consume_label(),
            b'~' => self.consume_tilde(),
            b'?' => self.consume_byte(T![?]),
            b'(' => self.consume_byte(T!['(']),
            b')' => self.consume_byte(T![')']),
            b',' => self.consume_byte(T![,]),
            b':' => self.consume_byte(T![:]),
            b'=' => self.consume_byte(T![=]),
            b'+' => self.consume_compound_assignment_operator(T![+], T![+=]),
            b'-' => self.consume_compound_assignment_operator(T![-], T![-=]),
            b'*' => self.consume_compound_assignment_operator(T![*], T![*=]),
            b'/' => self.consume_compound_assignment_operator(T![/], T![/=]),
            b';' => self.consume_byte(T![;]),
            b'|' => self.consume_byte(T![|]),
            b'%' => self.consume_byte(T![%]),
            b'^' => self.consume_byte(T![^]),
            b'.' if matches!(self.peek_byte(), Some(b'0'..=b'9')) && self.follows_operator() => {
                self.advance(1);
                while matches!(self.current_byte(), Some(b'0'..=b'9')) {
                    self.advance(1);
                }
                L4G_NUMBER_LITERAL
            }
            b'.' => {
                self.advance(1);
                if self.current_byte() == Some(b'.') {
                    self.advance(1);
                    T![..]
                } else {
                    T![.]
                }
            }
            b'<' => {
                self.advance(1);
                match self.current_byte() {
                    Some(b'=') => self.consume_byte(T![<=]),
                    Some(b'>') => self.consume_byte(T![<>]),
                    _ => self.consume_spaced_less_equal(),
                }
            }
            b'>' => {
                self.advance(1);
                if self.current_byte() == Some(b'=') {
                    self.consume_byte(T![>=])
                } else {
                    T![>]
                }
            }
            b'!' => self.consume_operator(T![!], T![!=]),
            b'0'..=b'9' => self.consume_number(),
            _ if is_name_start(current) => self.consume_word(),
            _ if self.position == 0 => {
                if let Some((bom, bom_size)) = self.consume_potential_bom(UNICODE_BOM) {
                    self.unicode_bom_length = bom_size;
                    return bom;
                }
                self.consume_unexpected_character()
            }
            _ => self.consume_unexpected_character(),
        }
    }

    /// An operator that is one byte, or two bytes when an `=` follows: `+` and `+=`.
    fn consume_operator(&mut self, single: L4gSyntaxKind, with_eq: L4gSyntaxKind) -> L4gSyntaxKind {
        self.advance(1);
        if self.current_byte() == Some(b'=') {
            self.advance(1);
            with_eq
        } else {
            single
        }
    }

    /// The length of the blanks and the single `=` ahead of the cursor, when blanks (or nothing) and then an `=` that
    /// no second `=` follows come next.
    fn eq_after_blanks(&self) -> Option<usize> {
        let mut offset = 0;
        while matches!(self.byte_at(offset), Some(b' ' | b'\t')) {
            offset += 1;
        }
        (self.byte_at(offset) == Some(b'=') && self.byte_at(offset + 1) != Some(b'='))
            .then_some(offset + 1)
    }

    /// An arithmetic operator or its compound assignment (`+` and `+=`). Real code writes blanks between the operator
    /// and the `=` (`A + = 1`, a string append), so they are one token, unless a second `=` follows.
    fn consume_compound_assignment_operator(
        &mut self,
        single: L4gSyntaxKind,
        with_eq: L4gSyntaxKind,
    ) -> L4gSyntaxKind {
        self.advance(1);
        if let Some(length) = self.eq_after_blanks() {
            self.advance(length);
            with_eq
        } else {
            single
        }
    }

    /// After a `<`: blanks then `=` make the one token `<=` (`If A < = 127`). `> =` and `! =` are not in real code, so
    /// they stay two tokens.
    fn consume_spaced_less_equal(&mut self) -> L4gSyntaxKind {
        if let Some(length) = self.eq_after_blanks() {
            self.advance(length);
            T![<=]
        } else {
            T![<]
        }
    }

    /// `&` continues a statement when it is the last thing on a line (before a comment) or the first thing on one.
    /// Anywhere else it is the logical and: `If A & B`.
    fn consume_ampersand(&mut self) -> L4gSyntaxKind {
        let bytes = self.source.as_bytes();
        // The scans stop at the first byte that is not blank, so a line with many `&` is scanned in linear time.
        let first_on_line = self.is_first_on_line();
        let last_on_line = bytes[self.position + 1..]
            .iter()
            .take_while(|byte| !matches!(byte, b'\n' | b'\r' | b'#'))
            .all(|byte| matches!(byte, b' ' | b'\t'));
        // Real Sage code ends a line with the logical and and starts the next line with the continuation `&`
        // (`If A = 1 & B = 2 &\n& C = 3`): the trailing one is an operator then.
        let leads_next = last_on_line
            && !first_on_line
            && self
                .line_after(self.position + 1)
                .is_some_and(starts_with_amp);
        self.advance(1);
        if leads_next {
            T![&]
        } else if first_on_line || last_on_line {
            self.state.after_continuation = true;
            CONTINUATION
        } else {
            T![&]
        }
    }

    /// Consumes one line end (`\n`, `\r\n` or `\r`) and decides if it ends a statement.
    fn consume_line_end(&mut self) -> L4gSyntaxKind {
        let consumed = self.consume_newline();
        debug_assert!(consumed);

        let continued = self.state.after_continuation || self.next_line_starts_with_continuation();
        self.state.after_continuation = false;

        if continued || self.state.at_statement_start {
            NEWLINE
        } else {
            EOL
        }
    }

    /// The text of the line after the one that holds `from`, if there is one.
    fn line_after(&self, from: usize) -> Option<&[u8]> {
        let rest = &self.source.as_bytes()[from..];
        let end = rest.iter().position(|b| matches!(b, b'\n' | b'\r'))?;
        let mut next = end + 1;
        if rest[end] == b'\r' && rest.get(next) == Some(&b'\n') {
            next += 1;
        }
        Some(&rest[next..])
    }

    /// `true` if the first thing on the next line, after blanks, is a `&`.
    fn next_line_starts_with_continuation(&self) -> bool {
        let rest = &self.source.as_bytes()[self.position..];
        for byte in rest {
            match byte {
                b' ' | b'\t' => {}
                b'&' => return true,
                _ => return false,
            }
        }
        false
    }

    fn consume_comment(&mut self) -> L4gSyntaxKind {
        self.assert_byte(b'#');
        let rest = &self.source.as_bytes()[self.position..];
        self.advance(
            rest.iter()
                .position(|b| matches!(b, b'\n' | b'\r'))
                .unwrap_or(rest.len()),
        );
        COMMENT
    }

    /// `"..."` or `'...'`. A backslash is an ordinary character. A doubled quote is one quote character.
    /// A string ends at its closing quote or at the end of the line.
    fn consume_string(&mut self, quote: u8) -> L4gSyntaxKind {
        let start = self.text_position();
        // Quotes and line endings are ASCII. Only update the lexer position at
        // those boundaries or EOF, even when the literal contains UTF-8.
        let bytes = self.source.as_bytes();
        let mut end = self.position + 1;
        while let Some(&byte) = bytes.get(end) {
            if matches!(byte, b'\n' | b'\r') {
                break;
            }
            end += 1;
            if byte == quote {
                if bytes.get(end) != Some(&quote) {
                    self.position = end;
                    return L4G_STRING_LITERAL;
                }
                end += 1;
            }
        }
        self.position = end;
        self.diagnostics.push(
            ParseDiagnostic::new(
                "String is missing a closing quote.",
                start..self.text_position(),
            )
            .with_hint(
                "Strings end at the line end; close the string with the same quote it opened with.",
            ),
        );
        L4G_STRING_LITERAL
    }

    /// `[`: the opening bracket of `[F:ALIAS]`, `[ALIAS]`, `[L]`, `[M:MASK]` or `[S]`, a date literal such as
    /// `[17/05/2019]`, or an error token when the line has no `]`.
    fn consume_bracket(&mut self) -> L4gSyntaxKind {
        self.assert_byte(b'[');
        let start = self.text_position();
        let mut offset = 1;
        let mut close = None;
        while let Some(chr) = self.byte_at(offset) {
            match chr {
                b']' => {
                    close = Some(offset);
                    break;
                }
                // A bracket holds no comment: a `#` before any `]` leaves the bracket unclosed.
                b'#' => break,
                // A bracket goes on over a line end when the next line starts with a continuation `&`.
                b'\n' | b'\r' => {
                    let from = self.position + offset;
                    let Some(next) = self.line_after(from).filter(|line| starts_with_amp(line))
                    else {
                        break;
                    };
                    let line_start = self.source.len() - next.len();
                    let amp = next.iter().position(|b| *b == b'&').unwrap_or(0);
                    offset = line_start + amp + 1 - self.position;
                }
                _ => offset += 1,
            }
        }
        let Some(close) = close else {
            // No `]` on this line: the rest of the line, up to a `#` comment, is one error token. A bracket holds no
            // `#`, so the comment stays a comment.
            let mut end = 1;
            while !matches!(self.byte_at(end), None | Some(b'\n' | b'\r' | b'#')) {
                end += 1;
            }
            self.advance(end);
            self.diagnostics.push(ParseDiagnostic::new(
                "Bracket is missing a closing `]` on the same line.",
                start..self.text_position(),
            ));
            return ERROR_TOKEN;
        };
        if is_date_text(&self.source.as_bytes()[self.position + 1..self.position + close]) {
            self.advance(close + 1);
            return L4G_DATE_LITERAL;
        }
        self.advance(1);
        self.state.in_bracket = true;
        T!['[']
    }

    /// A token between a `[` and its `]`: a word (never a keyword), a `:` or the closing `]`.
    fn consume_in_bracket(&mut self, current: u8) -> L4gSyntaxKind {
        match current {
            b']' => {
                self.state.in_bracket = false;
                self.consume_byte(T![']'])
            }
            b':' => self.consume_byte(T![:]),
            b'\n' | b'\r' => self.consume_line_end(),
            // Only a `&` that starts a line continues the bracket.
            b'&' if self.is_first_on_line() => self.consume_ampersand(),
            b'\t' | b' ' => {
                self.consume_blanks();
                WHITESPACE
            }
            _ if is_name_continue(current) => {
                while self.current_byte().is_some_and(is_name_continue) {
                    self.advance(1);
                }
                IDENT
            }
            _ => self.consume_unexpected_character(),
        }
    }

    /// `~=` (the Link operator). A `~` alone is not part of the language.
    fn consume_tilde(&mut self) -> L4gSyntaxKind {
        if self.byte_at(1) == Some(b'=') {
            self.advance(2);
            T![~=]
        } else {
            self.consume_unexpected_character()
        }
    }

    /// `$NAME`
    fn consume_label(&mut self) -> L4gSyntaxKind {
        self.assert_byte(b'$');
        let start = self.text_position();
        self.advance(1);
        match self.current_byte() {
            // A label is `$` and a name: no trailing `$` and no blank after the `$`.
            Some(b) if is_name_start(b) => {
                while self.current_byte().is_some_and(is_name_continue) {
                    self.advance(1);
                }
                L4G_LABEL_LITERAL
            }
            _ => {
                self.diagnostics.push(ParseDiagnostic::new(
                    "A label is `$` followed by a name.",
                    start..self.text_position(),
                ));
                ERROR_TOKEN
            }
        }
    }

    /// `true` if only blanks lie between the start of the line and the cursor.
    fn is_first_on_line(&self) -> bool {
        self.source.as_bytes()[self.unicode_bom_length..self.position]
            .iter()
            .rev()
            .take_while(|byte| !matches!(byte, b'\n' | b'\r'))
            .all(|byte| matches!(byte, b' ' | b'\t'))
    }

    /// `true` if the last byte before the cursor that is not a blank is an operator, `(`, `,` or `=`, so that a `.`
    /// followed by a digit starts a number (`*.25`) instead of continuing a name (`A.5`).
    fn follows_operator(&self) -> bool {
        self.source.as_bytes()[..self.position]
            .iter()
            .rev()
            .find(|b| !matches!(b, b' ' | b'\t'))
            .is_some_and(|b| {
                matches!(
                    b,
                    b'(' | b',' | b'=' | b'+' | b'-' | b'*' | b'/' | b'<' | b'>' | b'^' | b'%'
                )
            })
    }

    /// `[0-9]+(.[0-9]*)?`. A trailing dot is part of the number (`1.`, `0.`) unless a second dot (`1..5`, an open range)
    /// or a name (`1.E5`, `2.mod`) follows it.
    fn consume_number(&mut self) -> L4gSyntaxKind {
        while matches!(self.current_byte(), Some(b'0'..=b'9')) {
            self.advance(1);
        }
        if self.current_byte() == Some(b'.') {
            match self.peek_byte() {
                Some(b'0'..=b'9') => {
                    self.advance(1);
                    while matches!(self.current_byte(), Some(b'0'..=b'9')) {
                        self.advance(1);
                    }
                }
                // `1...9` is the number `1.` and the range `..9`; `1..9` is the number `1` and the range.
                Some(b'.') => {
                    if self.source.as_bytes().get(self.position + 2) == Some(&b'.') {
                        self.advance(1);
                    }
                }
                Some(next) if is_name_start(next) => {}
                _ => self.advance(1),
            }
        }
        L4G_NUMBER_LITERAL
    }

    /// Spaces and tabs only: any other blank byte is not a blank in this language.
    fn consume_blanks(&mut self) {
        while matches!(self.current_byte(), Some(b' ' | b'\t')) {
            self.advance(1);
        }
    }

    fn consume_name_characters(&mut self) {
        while let Some(b) = self.current_byte() {
            if is_name_continue(b) {
                self.advance(1);
            } else {
                break;
            }
        }
        // A trailing `$` is part of the name: `left$`, `num$`
        if self.current_byte() == Some(b'$') {
            self.advance(1);
        }
    }

    /// A name or a keyword. Keywords are case-insensitive. A name with a trailing `$` is never a keyword.
    fn consume_word(&mut self) -> L4gSyntaxKind {
        let start = self.position;
        self.consume_name_characters();
        let text = &self.source[start..self.position];
        L4gSyntaxKind::from_keyword(text.to_ascii_lowercase_cow().as_ref()).unwrap_or(IDENT)
    }

    /// A run of characters that start no token is one `ERROR_TOKEN` with one diagnostic, so a line of junk is not a
    /// diagnostic per character.
    fn consume_unexpected_character(&mut self) -> L4gSyntaxKind {
        self.assert_current_char_boundary();

        let start = self.position;
        self.advance_char_unchecked();
        while let Some(byte) = self.current_byte() {
            if byte.is_ascii() && self.starts_token(byte) {
                break;
            }
            self.advance_byte_or_char(byte);
        }

        let text = &self.source[start..self.position];
        let count = text.chars().count();
        let message = if count == 1 {
            format!("Unexpected character `{text}`.")
        } else if count <= MAX_QUOTED_CHARACTERS {
            format!("Unexpected characters `{text}`.")
        } else {
            let shown: String = text.chars().take(MAX_QUOTED_CHARACTERS).collect();
            format!("Unexpected characters `{shown}...` ({count} in all).")
        };
        self.diagnostics.push(ParseDiagnostic::new(
            message,
            TextSize::from(start as u32)..self.text_position(),
        ));

        ERROR_TOKEN
    }

    /// `true` if an ASCII byte starts a token (or ends the run of unexpected characters) in the current context.
    fn starts_token(&self, byte: u8) -> bool {
        if self.state.in_bracket {
            return matches!(byte, b']' | b':' | b' ' | b'\t' | b'\n' | b'\r')
                || is_name_continue(byte);
        }
        match byte {
            b'~' => self.byte_at(1) == Some(b'='),
            b'\n' | b'\r' | b'\t' | b' ' | b'#' | b'&' | b'"' | b'\'' | b'[' | b'$' | b'?'
            | b'(' | b')' | b',' | b':' | b'=' | b'+' | b'-' | b'*' | b'/' | b';' | b'|' | b'%'
            | b'.' | b'<' | b'>' | b'!' | b'^' => true,
            _ => is_name_continue(byte),
        }
    }
}

/// The most characters of an unexpected run that a message quotes.
const MAX_QUOTED_CHARACTERS: usize = 16;

/// A date between brackets: three groups of digits split by `/`, blanks allowed around a slash (`17/05/2019`, `0/0/0`,
/// `0 / 0 / 0`). Sage's Date page writes `[1/1/1600]` and `[0/0/0]`; real scripts use `[01/01/00]` and `[0 / 0 / 0]`.
/// No page or script writes a time between brackets, so there is no time literal.
fn is_date_text(text: &[u8]) -> bool {
    let mut groups = 0;
    for part in text.split(|b| *b == b'/') {
        let digits = part.trim_ascii();
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return false;
        }
        groups += 1;
    }
    groups == 3
}

fn starts_with_amp(line: &[u8]) -> bool {
    line.iter().find(|b| !matches!(b, b' ' | b'\t')) == Some(&b'&')
}

fn is_name_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_name_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
