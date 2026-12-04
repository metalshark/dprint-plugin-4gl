//! Every token set the parser uses, in one place. A word is listed once per role, and the test at the end checks the
//! roles that overlap.

use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_parser::prelude::*;

/// Words that may be used as a name where a name is expected: every word that is not part of the block structure,
/// a clause or an operator.
pub(crate) const NAME_SET: TokenSet<L4gSyntaxKind> = token_set![
    IDENT,
    LOCAL_KW,
    GLOBAL_KW,
    CONST_KW,
    VARIABLE_KW,
    VALUE_KW,
    EXTERN_KW,
    FILE_KW,
    MASK_KW,
    INTEGER_KW,
    SHORTINT_KW,
    TINYINT_KW,
    DECIMAL_KW,
    DOUBLE_KW,
    FLOAT_KW,
    BOOLEAN_KW,
    CHAR_KW,
    SCHAR_KW,
    DATE_KW,
    DATETIME_KW,
    CLBFILE_KW,
    BLBFILE_KW,
    INSTANCE_KW,
    UUIDENT_KW,
    LIBELLE_KW,
    SIZED_KW,
    FIRST_KW,
    LAST_KW,
    LOCK_KW,
    UNLOCK_KW,
    GOTO_KW,
    METHOD_KW,
    FMETHOD_KW,
    READ_KW,
    READLOCK_KW,
    LOOK_KW,
    LINK_KW,
    FILTER_KW,
    WRITE_KW,
    REWRITE_KW,
    DELETE_KW,
    UPDATE_KW,
    TRBEGIN_KW,
    COMMIT_KW,
    ROLLBACK_KW,
    EXECSQL_KW,
    TITLED_KW,
    NEWINSTANCE_KW,
    ALLOCGROUP_KW,
    FUNCIU_KW,
    PREV_KW,
    CURR_KW,
];

/// The words that start a clause: `Where cond`, `With a = 1`, `From x`, ...
pub(crate) const CLAUSE_SET: TokenSet<L4gSyntaxKind> = token_set![
    WHERE_KW, WITH_KW, FROM_KW, SQL_KW, AS_KW, TO_KW, STEP_KW, BY_KW, USING_KW, ORDER_KW, ASC_KW,
    DESC_KW, FIRST_KW, LAST_KW,
];

/// The words that start a typed clause: `Where cond`, `With a = 1`, `From x`, ... `First` and `Last` are read modes, and
/// `By`, `Asc` and `Desc` belong to `Order By`, so none of them starts a clause.
pub(crate) const TYPED_CLAUSE_SET: TokenSet<L4gSyntaxKind> = token_set![
    WHERE_KW, WITH_KW, FROM_KW, SQL_KW, AS_KW, TO_KW, STEP_KW, USING_KW, ORDER_KW,
];

/// The words that close or continue a block, and so end the statement that holds them: `Elsif`, `Else`, `Endif`,
/// `When`, `Endcase`, `Wend`, `Until`, `Next`.
pub(crate) const CLOSER_SET: TokenSet<L4gSyntaxKind> = token_set![
    ELSIF_KW, ELSE_KW, ENDIF_KW, WHEN_KW, ENDCASE_KW, WEND_KW, UNTIL_KW, NEXT_KW,
];

/// The closers, and `Default`, which continues a `Case` unless it starts a declaration (`Default File`).
pub(crate) const BLOCK_WORD_SET: TokenSet<L4gSyntaxKind> = CLOSER_SET.union(token_set![DEFAULT_KW]);

/// A statement ends at a line end, at a `:`, at the end of the file, at a closer, or at a word that starts a program
/// unit. `Default` ends a statement only when it is not a declaration, which `is_nth_at_statement_end` decides.
pub(crate) const STATEMENT_END_SET: TokenSet<L4gSyntaxKind> =
    token_set![EOL, COLON, EOF, SUBPROG_KW, FUNPROG_KW].union(CLOSER_SET);

/// The verbs of `L4gDatabaseStatement`, the same list as the grammar.
pub(crate) const DATABASE_VERB_SET: TokenSet<L4gSyntaxKind> = token_set![
    READ_KW,
    READLOCK_KW,
    LOOK_KW,
    LINK_KW,
    FILTER_KW,
    WRITE_KW,
    REWRITE_KW,
    DELETE_KW,
    UPDATE_KW,
    TRBEGIN_KW,
    COMMIT_KW,
    ROLLBACK_KW,
    EXECSQL_KW,
];

/// The words that open a declaration: `Local`, `Global`, `Const`, `Variable`, `Value`, `Extern`.
pub(crate) const DECLARATION_SCOPE_SET: TokenSet<L4gSyntaxKind> = token_set![
    LOCAL_KW,
    GLOBAL_KW,
    CONST_KW,
    VARIABLE_KW,
    VALUE_KW,
    EXTERN_KW
];

/// The type words of a declaration.
pub(crate) const TYPE_SET: TokenSet<L4gSyntaxKind> = token_set![
    INTEGER_KW,
    SHORTINT_KW,
    TINYINT_KW,
    DECIMAL_KW,
    DOUBLE_KW,
    FLOAT_KW,
    BOOLEAN_KW,
    CHAR_KW,
    SCHAR_KW,
    DATE_KW,
    DATETIME_KW,
    CLBFILE_KW,
    BLBFILE_KW,
    FILE_KW,
    INSTANCE_KW,
    UUIDENT_KW,
    LIBELLE_KW,
];

/// The operators of an assignment: `=`, `+=`, `-=`, `*=`, `/=`.
pub(crate) const ASSIGNMENT_OPERATOR_SET: TokenSet<L4gSyntaxKind> =
    token_set![EQ, PLUSEQ, MINUSEQ, STAREQ, SLASHEQ];

#[cfg(test)]
mod tests {
    use super::*;

    /// A word can be a name and a clause start, and the call order decides which. Only `First` and `Last` are both:
    /// they are read modes, which the statement rules read before they look for a clause.
    #[test]
    fn names_and_clause_words_overlap_only_on_the_read_modes() {
        for kind in [
            WHERE_KW, WITH_KW, FROM_KW, SQL_KW, AS_KW, TO_KW, STEP_KW, BY_KW, USING_KW, ORDER_KW,
            ASC_KW, DESC_KW,
        ] {
            assert!(!NAME_SET.contains(kind), "{kind:?}");
        }
        for kind in [FIRST_KW, LAST_KW] {
            assert!(NAME_SET.contains(kind) && CLAUSE_SET.contains(kind));
            assert!(!TYPED_CLAUSE_SET.contains(kind));
        }
    }

    /// The database verbs are names, and the words that close a block are not, except `Default`, which the statement
    /// end decides.
    #[test]
    fn verbs_are_names_and_closers_are_not() {
        for kind in [READ_KW, WRITE_KW, TRBEGIN_KW, COMMIT_KW, EXECSQL_KW] {
            assert!(DATABASE_VERB_SET.contains(kind) && NAME_SET.contains(kind));
        }
        for kind in [ELSE_KW, ENDIF_KW, WHEN_KW, WEND_KW, UNTIL_KW, NEXT_KW] {
            assert!(CLOSER_SET.contains(kind) && !NAME_SET.contains(kind));
        }
        assert!(BLOCK_WORD_SET.contains(DEFAULT_KW) && !STATEMENT_END_SET.contains(DEFAULT_KW));
    }
}
