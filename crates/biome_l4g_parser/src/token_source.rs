use crate::lexer::L4gLexer;
use biome_l4g_syntax::L4gSyntaxKind::{EOF, EOL, UNICODE_BOM};
use biome_l4g_syntax::{L4gSyntaxKind, TextRange};
use biome_parser::diagnostic::ParseDiagnostic;
use biome_parser::lexer::BufferedLexer;
use biome_parser::prelude::TokenSource;
use biome_parser::token_source::{TokenSourceWithBufferedLexer, Trivia};
use biome_rowan::TriviaPieceKind;

pub(crate) struct L4gTokenSource<'source> {
    lexer: BufferedLexer<L4gSyntaxKind, L4gLexer<'source>>,
    trivia_list: Vec<Trivia>,
}

impl<'source> L4gTokenSource<'source> {
    pub fn from_str(source: &'source str) -> Self {
        let mut source = Self {
            lexer: BufferedLexer::new(L4gLexer::from_str(source)),
            trivia_list: Vec::new(),
        };

        source.next_non_trivia_token(true);
        source
    }

    fn next_non_trivia_token(&mut self, first_token: bool) {
        // Trivia after an `EOL` is on the next line, so it is leading trivia of the next token. So is trivia after the BOM.
        let mut trailing = !first_token && !matches!(self.lexer.current(), EOL | UNICODE_BOM);

        loop {
            let kind = self.lexer.next_token(());

            let trivia_kind = TriviaPieceKind::try_from(kind);

            match trivia_kind {
                Err(_) => {
                    // Not trivia
                    break;
                }
                Ok(trivia_kind) => {
                    if trivia_kind.is_newline() {
                        trailing = false;
                    }

                    self.trivia_list
                        .push(Trivia::new(trivia_kind, self.current_range(), trailing));
                }
            }
        }
    }
}

impl TokenSource for L4gTokenSource<'_> {
    type Kind = L4gSyntaxKind;

    fn current(&self) -> Self::Kind {
        self.lexer.current()
    }

    fn current_range(&self) -> TextRange {
        self.lexer.current_range()
    }

    fn text(&self) -> &str {
        self.lexer.source()
    }

    fn has_preceding_line_break(&self) -> bool {
        self.lexer.has_preceding_line_break()
    }

    fn bump(&mut self) {
        if self.current() != EOF {
            self.next_non_trivia_token(false)
        }
    }

    fn skip_as_trivia(&mut self) {
        if self.current() != EOF {
            self.trivia_list.push(Trivia::new(
                TriviaPieceKind::Skipped,
                self.current_range(),
                false,
            ));

            self.next_non_trivia_token(false)
        }
    }

    fn finish(self) -> (Vec<Trivia>, Vec<ParseDiagnostic>) {
        (self.trivia_list, self.lexer.finish())
    }
}

impl<'source> TokenSourceWithBufferedLexer<L4gLexer<'source>> for L4gTokenSource<'source> {
    fn lexer(&mut self) -> &mut BufferedLexer<L4gSyntaxKind, L4gLexer<'source>> {
        &mut self.lexer
    }
}
