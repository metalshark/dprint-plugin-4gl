//! The tree as the formatter guarantees to keep it: node kinds, token texts and comments in order.

use biome_l4g_formatter::{ClassCase, IdentifierCase, L4gFormatOptions};
use biome_l4g_syntax::{
    L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken, is_builtin_function, is_command_verb,
};
use biome_rowan::{Direction, NodeOrToken, WalkEvent};
use biome_string_case::StrOnlyExtension;

/// The comments of a tree as written back: the text as written, without trailing blanks.
fn comment_key(raw: &str) -> String {
    format!("comment {}", raw.trim_end())
}

/// The text of a token as the options may have written it. Only what an option re-cases is folded: keywords,
/// built-in functions and command verbs (keywordCase, functionCase), class and alias words (classCase) and names
/// (identifierCase). Everything else, strings included, compares exactly.
fn token_key(token: &L4gSyntaxToken, options: &L4gFormatOptions) -> String {
    let text = token.text_trimmed();
    let fold = || text.to_lowercase_cow().into_owned();
    let kind = token.kind();
    if kind.is_keyword() {
        return fold();
    }
    if kind == IDENT {
        if is_builtin_function(text) || is_command_verb(text) {
            return fold();
        }
        let parent = token.parent().map(|p| p.kind());
        let grand = token.parent().and_then(|p| p.parent()).map(|g| g.kind());
        let in_bracket = matches!(parent, Some(L4G_CLASS_PREFIX | L4G_ALIAS_REFERENCE))
            || (parent == Some(L4G_NAME_BINDING) && grand == Some(L4G_ALIAS_BINDING));
        let folded = if in_bracket {
            options.class_case != ClassCase::Keep
        } else {
            options.identifier_case != IdentifierCase::Keep
        };
        return if folded { fold() } else { text.to_string() };
    }
    if kind == L4G_LABEL_LITERAL && options.identifier_case != IdentifierCase::Keep {
        return fold();
    }
    text.to_string()
}

/// The tree without trivia and statement separators: node kinds and token texts in order (case-exact apart from what
/// the options re-case), then the number of comments and the comments in order.
pub fn tree_key(root: &L4gSyntaxNode, options: &L4gFormatOptions) -> Vec<String> {
    let mut key = Vec::new();
    let mut comments = Vec::new();
    let mut skip = 0usize;
    for event in root.preorder_with_tokens(Direction::Next) {
        match event {
            WalkEvent::Enter(NodeOrToken::Node(n)) => {
                if skip > 0 || n.kind() == L4G_STATEMENT_SEPARATOR {
                    skip += 1;
                } else {
                    key.push(format!("{:?}", n.kind()));
                }
            }
            WalkEvent::Leave(NodeOrToken::Node(_)) => {
                skip = skip.saturating_sub(1);
            }
            WalkEvent::Enter(NodeOrToken::Token(t)) => {
                if skip == 0 {
                    key.push(format!("{:?} {}", t.kind(), token_key(&t, options)));
                }
                for piece in t
                    .leading_trivia()
                    .pieces()
                    .chain(t.trailing_trivia().pieces())
                {
                    if piece.is_comments() {
                        comments.push(comment_key(piece.text()));
                    }
                }
            }
            WalkEvent::Leave(NodeOrToken::Token(_)) => {}
        }
    }
    key.push(format!("--comments: {}--", comments.len()));
    key.extend(comments);
    key
}
