//! The case of the words a token is written with: keywords (`keywordCase`), built-in function names
//! (`functionCase`), identifiers declared in the script (`identifierCase`) and class prefixes (`classCase`).

use crate::context::*;
use crate::declared_names::Declared;
use biome_l4g_syntax::{L4gSyntaxKind, L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken};
use biome_l4g_syntax::{is_builtin_function, is_command_verb};
use biome_string_case::StrOnlyExtension;
use std::borrow::Cow;

/// `text` in upper case.
fn upper(text: &str) -> Cow<'_, str> {
    Cow::Owned(text.to_uppercase())
}

/// A keyword written in `keywordCase`.
fn keyword_text<'t>(options: &L4gFormatOptions, text: &'t str) -> Cow<'t, str> {
    match options.keyword_case {
        KeywordCase::Keep => Cow::Borrowed(text),
        KeywordCase::Upper => upper(text),
        KeywordCase::Lower => text.to_lowercase_cow(),
        KeywordCase::Title => {
            let mut chars = text.chars();
            let Some(first) = chars.next() else {
                return Cow::Borrowed(text);
            };
            let mut out: String = first.to_uppercase().collect();
            out.push_str(&chars.as_str().to_lowercase_cow());
            Cow::Owned(out)
        }
    }
}

/// A function name written in `functionCase`.
fn function_text<'t>(options: &L4gFormatOptions, text: &'t str) -> Cow<'t, str> {
    match options.function_case {
        FunctionCase::Keep => Cow::Borrowed(text),
        FunctionCase::Upper => upper(text),
        FunctionCase::Lower => text.to_lowercase_cow(),
    }
}

/// `true` for a node that holds one name.
fn is_name_node(kind: L4gSyntaxKind) -> bool {
    matches!(
        kind,
        L4G_NAME_BINDING | L4G_NAME_REFERENCE | L4G_LITERAL_NAME | L4G_ALIAS_REFERENCE
    )
}

/// `true` for a word between the brackets of a class or alias: `F` and `ALIAS` of `[F:ALIAS]`.
fn in_class_bracket(parent: L4gSyntaxKind, grand: L4gSyntaxKind) -> bool {
    matches!(parent, L4G_CLASS_PREFIX | L4G_ALIAS_REFERENCE)
        || (parent == L4G_NAME_BINDING && grand == L4G_ALIAS_BINDING)
}

/// `true` for the member of a `[S]` reference: the field name of `[S]FSTAT`.
fn is_system_class_member(name: &L4gSyntaxNode) -> bool {
    name.parent()
        .filter(|p| p.kind() == L4G_FIELD_REFERENCE)
        .and_then(|p| p.first_child())
        .is_some_and(|class| {
            class.kind() == L4G_CLASS_REFERENCE
                && class.text_trimmed().to_string().eq_ignore_ascii_case("[s]")
        })
}

/// The text a token is written with.
///
/// The words this changes are keywords, command verbs, built-in function names, class prefixes and names declared in
/// the script. The lexer builds each of them from ASCII letters, digits and `_` (and a trailing `$`, or a leading `$`
/// of a label); a keyword is looked up by its ASCII lower case, and a declared name is matched by its ASCII lower
/// case, so it spells the same bytes up to the case of ASCII letters. ASCII case mapping never changes a width, so the
/// line planner measures the source text and only this function, called when the token is written, spells the case.
pub(crate) fn token_text<'t>(
    token: &'t L4gSyntaxToken,
    options: &L4gFormatOptions,
    declared: &Declared,
) -> Cow<'t, str> {
    let kind = token.kind();
    let text = token.text_trimmed();
    let parent = token.parent();
    let parent_kind = parent.as_ref().map(|p| p.kind());
    if kind.is_keyword() && !parent_kind.is_some_and(is_name_node) {
        // A keyword used as a data word in a command or a clause keeps its case: only the verb and the clause
        // keyword (the first token of the node) follow keywordCase.
        if matches!(
            parent_kind,
            Some(L4G_COMMAND_STATEMENT | L4G_COMMAND_ARGUMENT_LIST | L4G_COMMAND_CLAUSE)
        ) && parent.as_ref().and_then(|p| p.first_token()).as_ref() != Some(token)
        {
            return Cow::Borrowed(text);
        }
        if matches!(kind, FUNC_KW | FMET_KW) {
            return function_text(options, text);
        }
        return keyword_text(options, text);
    }
    match kind {
        IDENT => {
            if matches!(
                parent_kind,
                Some(
                    L4G_COMMAND_STATEMENT
                        | L4G_ON_EVENT_CALL_STATEMENT
                        | L4G_ON_EVENT_GOSUB_STATEMENT
                )
            ) {
                if is_command_verb(text) {
                    return keyword_text(options, text);
                }
                return Cow::Borrowed(text);
            }
            let Some(parent) = parent else {
                return Cow::Borrowed(text);
            };
            let grand = parent.parent().map_or(L4G_BOGUS, |g| g.kind());
            if in_class_bracket(parent.kind(), grand) {
                return if options.class_case == ClassCase::Upper {
                    upper(text)
                } else {
                    Cow::Borrowed(text)
                };
            }
            // Members, field names and the parts of a qualified name are looked up outside the script: kept as written.
            if parent.kind() == L4G_LITERAL_NAME {
                // `[S]FSTAT`: the built-in functions are reached through the `S` class.
                if is_builtin_function(text) && is_system_class_member(&parent) {
                    return function_text(options, text);
                }
                return Cow::Borrowed(text);
            }
            // A built-in written with or without parentheses (`len(X)`, `fstat`) follows functionCase unless a
            // declaration in the script shadows it.
            let assignment_target =
                grand == L4G_ASSIGNMENT_STATEMENT && parent.prev_sibling_or_token().is_none();
            if parent.kind() == L4G_NAME_REFERENCE
                && !assignment_target
                && is_builtin_function(text)
                && declared.lookup(&parent, text).is_none()
            {
                return function_text(options, text);
            }
            if options.identifier_case == IdentifierCase::Declaration
                && matches!(
                    parent_kind,
                    Some(
                        L4G_NAME_BINDING
                            | L4G_NAME_REFERENCE
                            | L4G_LABEL_REFERENCE
                            | L4G_LABEL_BINDING
                    )
                )
                && let Some(d) = declared.lookup(&parent, text)
            {
                return Cow::Owned(d.to_string());
            }
            Cow::Borrowed(text)
        }
        L4G_LABEL_LITERAL if options.identifier_case == IdentifierCase::Declaration => {
            if let Some(parent) = token.parent()
                && let Some(d) = declared.lookup(&parent, text.trim_start_matches('$'))
            {
                return Cow::Owned(format!("${d}"));
            }
            Cow::Borrowed(text)
        }
        _ => Cow::Borrowed(text),
    }
}

#[cfg(test)]
mod tests {
    use super::{Declared, token_text};
    use crate::context::{ClassCase, FunctionCase, IdentifierCase, KeywordCase, L4gFormatOptions};
    use biome_l4g_parser::parse_l4g;
    use biome_rowan::Direction;
    use unicode_width::UnicodeWidthStr;

    /// The line planner measures the source text of a word and the token rule writes `token_text`, so no option may
    /// change the width of a word.
    #[test]
    fn no_case_option_changes_the_width_of_a_word() {
        let source = "LOCAL integer ABC, Def\nabc = LEN(\"x\") + Fstat(1) + [s]fstat\n\
                      [f:alias]field = 1\n$LAB : GoTo $lab\nOpenO Value Titled ABC With 1\n";
        let parse = parse_l4g(source);
        let root = parse.syntax();
        let declared = Declared::collect(&root);
        let mut options = L4gFormatOptions::default();
        for keyword_case in [
            KeywordCase::Title,
            KeywordCase::Upper,
            KeywordCase::Lower,
            KeywordCase::Keep,
        ] {
            for function_case in [FunctionCase::Lower, FunctionCase::Upper, FunctionCase::Keep] {
                for identifier_case in [IdentifierCase::Keep, IdentifierCase::Declaration] {
                    for class_case in [ClassCase::Keep, ClassCase::Upper] {
                        options.keyword_case = keyword_case;
                        options.function_case = function_case;
                        options.identifier_case = identifier_case;
                        options.class_case = class_case;
                        for token in root.descendants_tokens(Direction::Next) {
                            let word = token_text(&token, &options, &declared);
                            assert_eq!(
                                UnicodeWidthStr::width(word.as_ref()),
                                UnicodeWidthStr::width(token.text_trimmed()),
                                "{:?} {}",
                                token.kind(),
                                token.text_trimmed()
                            );
                        }
                    }
                }
            }
        }
    }
}
