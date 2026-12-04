//! The scans of a line that the statement rules need. They read tokens ahead as far as the line end, because the lexer
//! has no line index and the language has no marker at the start of a line that tells the answer.

use super::L4gParser;
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_parser::prelude::*;
use biome_rowan::TextSize;

/// A scan for an `Endif` on one line, from `from` (the offset of the token it started at) to `stop`: the offset of the
/// first `Endif` found, or of the line end when there is none. The scan is remembered, so a line with many `:` is
/// scanned once and not once per `:`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct EndifScan {
    from: TextSize,
    stop: TextSize,
    found: bool,
}

impl EndifScan {
    /// `true` if the scan answers for a cursor at `here`.
    fn covers(&self, here: TextSize) -> bool {
        self.from <= here && here <= self.stop && (!self.found || here < self.stop)
    }
}

impl L4gParser<'_> {
    /// `true` if an `Endif` follows on the line, looking from the current token.
    pub(crate) fn has_endif_on_line(&mut self) -> bool {
        let here = self.cur_range().start();
        if let Some(scan) = self.endif_scan
            && scan.covers(here)
        {
            return scan.found;
        }
        let mut n = 1;
        let (stop, found) = loop {
            match self.nth(n) {
                ENDIF_KW => break (self.nth_start(n), true),
                EOL | EOF => break (self.nth_start(n), false),
                _ => n += 1,
            }
        };
        self.endif_scan = Some(EndifScan {
            from: here,
            stop,
            found,
        });
        found
    }

    /// The first token of the line after the current one: skips to the next `EOL` or `EOF`, then reads the token that
    /// follows it.
    pub(crate) fn first_token_of_next_line(&mut self) -> L4gSyntaxKind {
        let mut n = 1;
        while !matches!(self.nth(n), EOL | EOF) {
            n += 1;
        }
        self.nth(n + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scan_is_remembered_for_a_line_with_many_separators() {
        let mut p = L4gParser::new("If A Then B : C : D : Endif\n");
        // At `If`: the scan runs and finds the `Endif`.
        assert!(p.has_endif_on_line());
        let first = p.endif_scan.expect("the scan is kept");
        assert!(first.found);
        // Move on a few tokens: the kept scan still answers, and is not replaced.
        for _ in 0..5 {
            p.bump_any();
        }
        assert!(p.has_endif_on_line());
        assert_eq!(p.endif_scan, Some(first));
    }

    #[test]
    fn the_scan_stops_at_the_line_end() {
        let mut p = L4gParser::new("A = 1 : B = 2\nEndif\n");
        assert!(!p.has_endif_on_line());
        let scan = p.endif_scan.expect("the scan is kept");
        assert!(!scan.found);
    }

    #[test]
    fn the_scan_is_made_again_on_the_next_line() {
        let mut p = L4gParser::new("A = 1\nIf B Then C : Endif\n");
        assert!(!p.has_endif_on_line());
        // Past the first line end.
        while p.cur() != IF_KW {
            p.bump_any();
        }
        assert!(p.has_endif_on_line());
    }

    #[test]
    fn the_first_token_of_the_next_line() {
        let mut p = L4gParser::new("End\nSubprog A\n");
        assert_eq!(p.first_token_of_next_line(), SUBPROG_KW);
        let mut p = L4gParser::new("End\n");
        assert_eq!(p.first_token_of_next_line(), EOF);
    }
}
