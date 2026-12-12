use biome_analyze::{ApplySuppression, SuppressionAction};
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxKind, L4gSyntaxToken};
use biome_rowan::{BatchMutation, TextRange, TriviaPieceKind};

pub(crate) struct L4gSuppressionAction;

impl SuppressionAction for L4gSuppressionAction {
    type Language = L4gLanguage;

    fn suppression_top_level_comment(&self, suppression_text: &str) -> String {
        format!("# {suppression_text}: <explanation> ")
    }

    fn find_token_for_inline_suppression(
        &self,
        token: L4gSyntaxToken,
    ) -> Option<ApplySuppression<Self::Language>> {
        let mut apply_suppression = ApplySuppression {
            token_has_trailing_comments: false,
            token_to_apply_suppression: token.clone(),
            should_insert_leading_newline: false,
        };

        // Find the token at the start of the suppressed token's line. A line end is a token of its own in this language,
        // so the line starts after the previous `EOL` token.
        let mut current_token = token;
        while let Some(prev_token) = current_token.prev_token() {
            if prev_token.kind() == L4gSyntaxKind::EOL {
                break;
            }
            current_token = prev_token;
        }

        apply_suppression.token_to_apply_suppression = current_token;
        Some(apply_suppression)
    }

    fn apply_inline_suppression(
        &self,
        mutation: &mut BatchMutation<Self::Language>,
        apply_suppression: ApplySuppression<Self::Language>,
        suppression_text: &str,
        suppression_reason: &str,
        diagnostic_text_range: &TextRange,
    ) {
        let ApplySuppression {
            token_to_apply_suppression: token,
            ..
        } = apply_suppression;

        let new_token = suppressed_token(
            &token,
            suppression_text,
            suppression_reason,
            diagnostic_text_range,
            "\n",
        );
        mutation.replace_token_discard_trivia(token, new_token);
    }
}

/// The token replaced by a line suppression and its replacement. The host can
/// diff this pair without committing the mutation and rebuilding the tree.
pub fn inline_suppression_tokens(
    root: &biome_l4g_syntax::L4gSyntaxNode,
    range: TextRange,
    category: &str,
    reason: Option<&str>,
) -> Option<(L4gSyntaxToken, L4gSyntaxToken)> {
    inline_suppression_tokens_with_newline(root, range, category, reason, "\n")
}

/// Like [`inline_suppression_tokens`], using the line ending of the host document.
pub fn inline_suppression_tokens_with_newline(
    root: &biome_l4g_syntax::L4gSyntaxNode,
    range: TextRange,
    category: &str,
    reason: Option<&str>,
    newline: &str,
) -> Option<(L4gSyntaxToken, L4gSyntaxToken)> {
    let token =
        L4gSuppressionAction.get_token_from_offset(root.token_at_offset(range.start()), &range)?;
    let first = L4gSuppressionAction
        .find_token_for_inline_suppression(token)?
        .token_to_apply_suppression;
    let replacement = suppressed_token(
        &first,
        &format!("biome-ignore {category}"),
        reason.unwrap_or("<explanation>"),
        &range,
        newline,
    );
    Some((first, replacement))
}

fn suppressed_token(
    token: &L4gSyntaxToken,
    suppression_text: &str,
    suppression_reason: &str,
    diagnostic_text_range: &TextRange,
    newline: &str,
) -> L4gSyntaxToken {
    // A line suppression covers the line below it, and suppression comments directly above one another all cover
    // the first line under them. So the comment goes directly above the line the diagnostic starts on, indented
    // like it: the token's own line, or a comment line in its leading trivia (`noCommentedCode`, a header).
    let pieces: Vec<_> = token.leading_trivia().pieces().collect();
    let start = diagnostic_text_range.start();
    let on_comment = pieces
        .iter()
        .position(|piece| piece.is_comments() && piece.text_range().contains_inclusive(start));
    let line_start = pieces[..on_comment.unwrap_or(pieces.len())]
        .iter()
        .rposition(|piece| piece.is_newline())
        .map_or(0, |index| index + 1);
    let suppression_comment = format!("# {suppression_text}: {suppression_reason}");
    let mut trivia: Vec<(TriviaPieceKind, &str)> = pieces[..line_start]
        .iter()
        .map(|piece| (piece.kind(), piece.text()))
        .collect();
    trivia.extend(
        pieces[line_start..]
            .iter()
            .take_while(|piece| piece.is_whitespace())
            .map(|piece| (piece.kind(), piece.text())),
    );
    trivia.push((TriviaPieceKind::SingleLineComment, &suppression_comment));
    trivia.push((TriviaPieceKind::Newline, newline));
    trivia.extend(
        pieces[line_start..]
            .iter()
            .map(|piece| (piece.kind(), piece.text())),
    );
    let trailing: Vec<_> = token.trailing_trivia().pieces().collect();
    token
        .clone()
        .with_leading_trivia(trivia)
        .with_trailing_trivia(trailing.iter().map(|piece| (piece.kind(), piece.text())))
}
