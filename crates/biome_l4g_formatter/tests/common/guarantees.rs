//! The guarantees of the formatter, checked by the spec runner and the option matrix.

#[path = "tree.rs"]
mod tree;

use biome_l4g_formatter::L4gFormatOptions;
use biome_l4g_parser::L4gParse;
use biome_l4g_syntax::{L4gSyntaxKind::L4G_DECLARATOR, L4gSyntaxNode};
use tree::tree_key;

/// Formats the parsed `text`, as a host that holds the parse result does: a file with parse errors is returned
/// unchanged unless `format_with_errors`.
fn format_parsed(
    options: &L4gFormatOptions,
    format_with_errors: bool,
    text: &str,
    parse: &L4gParse,
) -> String {
    if parse.has_errors() && !format_with_errors {
        return text.to_string();
    }
    biome_l4g_formatter::format(options.clone(), &parse.syntax())
        .expect("the formatter does not fail")
}

/// The names of the declarators, in order. Splitting a declaration list is the one option that changes the tree.
fn declared_names(root: &L4gSyntaxNode) -> Vec<String> {
    root.descendants()
        .filter(|n| n.kind() == L4G_DECLARATOR)
        .filter_map(|n| n.first_token())
        .map(|t| t.text_trimmed().to_string())
        .collect()
}

/// The shared guarantees of the formatter for one input and one option set: formatting is idempotent, the output has
/// the parse diagnostics of the input, and the tree, tokens and comments survive (declared names only, when
/// declarations are split). Returns the output. Panics with `context` on a violation. Each text is parsed once.
pub fn check_guarantees(
    options: &L4gFormatOptions,
    format_with_errors: bool,
    input: &str,
    context: &str,
) -> String {
    let before = biome_l4g_parser::parse_l4g(input);
    let output = format_parsed(options, format_with_errors, input, &before);
    let after = biome_l4g_parser::parse_l4g(&output);
    assert_eq!(
        output,
        format_parsed(options, format_with_errors, &output, &after),
        "{context}: formatting is not idempotent"
    );
    if before.has_errors() && !format_with_errors {
        assert_eq!(
            output, input,
            "{context}: a file with parse errors is returned unchanged"
        );
    }
    assert_eq!(
        before.diagnostics().len(),
        after.diagnostics().len(),
        "{context}: formatting changed the parse diagnostics"
    );
    if options.split_declarations {
        assert_eq!(
            declared_names(&before.syntax()),
            declared_names(&after.syntax()),
            "{context}: splitting declarations changed the declared names"
        );
    } else {
        assert_eq!(
            tree_key(&before.syntax(), options),
            tree_key(&after.syntax(), options),
            "{context}: formatting changed the tree, the tokens or the comments"
        );
    }
    output
}
