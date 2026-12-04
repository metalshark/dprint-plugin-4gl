//! Declarations: splits a `Local Integer A, B` into one statement per declarator (`splitDeclarations`) and reads
//! the columns of a declaration for the alignment rule.

use crate::continuation::{LineToken, join};
use crate::spacing::TokenContext;
use biome_l4g_syntax::{L4gSyntaxKind, L4gSyntaxKind::*, L4gSyntaxToken, TextSize};

/// A token of a statement with the facts the planner reads.
pub(crate) struct StatementToken {
    pub token: L4gSyntaxToken,
    /// What the line is measured, spaced and wrapped from.
    pub line_token: LineToken,
    /// The kinds around the token, which decide the blank before it and the columns of a declaration.
    pub context: TokenContext,
    /// The start of the declarator that holds the token, when `splitDeclarations` needs it; `None` for the tokens
    /// before the first declarator, and for every token when the declaration is not split.
    pub decl: Option<TextSize>,
}

/// The kind of a declaration line. Consecutive declarations of one kind and depth are aligned together, and a blank
/// line goes between the groups of one kind at the top of a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeclClass {
    /// `Variable`, `Value` and `Extern`.
    Shared,
    /// A `File` declaration.
    File,
    /// Any other scope (`Local`, `Global`, a bare type).
    Local,
}

/// The columns of a declaration line, for the alignment rule.
#[derive(Debug, Clone)]
pub(crate) struct Cells {
    pub class: DeclClass,
    pub cols: Vec<String>,
    /// The index (in the line's tokens) of the first token of each column.
    pub starts: Vec<usize>,
}

/// The lines a declaration is written as when each declarator goes on a line of its own: the tokens before the first
/// declarator (the scope and the type) start every line, followed by the tokens of one declarator. A declaration
/// with fewer than two declarators is one line.
pub(crate) fn split_declarators(toks: &[StatementToken]) -> Vec<Vec<&StatementToken>> {
    let prefix: Vec<&StatementToken> = toks.iter().take_while(|t| t.decl.is_none()).collect();
    let mut keys: Vec<TextSize> = Vec::new();
    let mut seen = rustc_hash::FxHashSet::default();
    for t in toks {
        if let Some(d) = t.decl
            && seen.insert(d)
        {
            keys.push(d);
        }
    }
    if keys.len() < 2 {
        return vec![toks.iter().collect()];
    }
    keys.into_iter()
        .map(|k| {
            let mut g = prefix.clone();
            g.extend(toks.iter().filter(|t| t.decl == Some(k)));
            g
        })
        .collect()
}

/// `Local Integer A, B` and `Local Mask NAME [ALIAS]`. `Default Mask` and a bare `Mask` are loose instructions.
/// `first` is the kind of the first token of the statement.
pub(crate) fn is_declaration(stmt_kind: L4gSyntaxKind, first: Option<L4gSyntaxKind>) -> bool {
    match stmt_kind {
        L4G_DECLARATION_STATEMENT => true,
        L4G_MASK_DECLARATION_STATEMENT => first.is_some_and(|k| !matches!(k, DEFAULT_KW | MASK_KW)),
        _ => false,
    }
}

/// The columns of a declaration: scope, type, then the rest (a file declaration: `File`, table, name, alias).
pub(crate) fn decl_cols(stmt_kind: &L4gSyntaxKind, g: &[&StatementToken]) -> Option<Cells> {
    let is_file = *stmt_kind == L4G_FILE_DECLARATION_STATEMENT;
    if !is_file && !is_declaration(*stmt_kind, g.first().map(|c| c.context.kind)) {
        return None;
    }
    let seg = |lo: usize, hi: usize| join(g[lo..hi].iter().map(|c| &c.line_token));
    let n = g.len();
    let scope = g[0].context.kind;
    let mut cols = vec![seg(0, 1)];
    let mut starts = vec![0];
    let class;
    if is_file {
        class = DeclClass::File;
        cols.push(if n > 1 { seg(1, 2) } else { String::new() });
        starts.push(1);
        let alias = (2..n)
            .find(|&i| g[i].context.kind == L_BRACK && g[i].context.parent == L4G_ALIAS_BINDING);
        match alias {
            Some(a) if a > 2 => {
                cols.push(seg(2, a));
                cols.push(seg(a, n));
                starts.extend([2, a]);
            }
            _ => {
                cols.push(seg(2.min(n), n));
                starts.push(2.min(n));
            }
        }
    } else {
        class = if matches!(scope, VARIABLE_KW | VALUE_KW | EXTERN_KW) {
            DeclClass::Shared
        } else {
            DeclClass::Local
        };
        if n > 1 && (g[1].context.parent == L4G_TYPE || g[1].context.kind == MASK_KW) {
            cols.push(seg(1, 2));
            cols.push(seg(2, n));
            starts.extend([1, 2]);
        } else {
            cols.push(String::new());
            cols.push(seg(1.min(n), n));
            starts.extend([1, 1]);
        }
    }
    Some(Cells {
        class,
        cols,
        starts,
    })
}
