//! The two ways a list recovers, as `recover` methods for the list traits of `biome_parser`, which require the method
//! on each list.

/// A `recover` method for a list whose element is not found at the cursor: the tokens up to `$stop` become one
/// `$kind` node, with the diagnostic `$error`, and the list goes on. `$stop` is a function of the parser that is `true`
/// where the element after it starts.
macro_rules! recover_into {
    ($kind:expr, $error:expr, $stop:expr) => {
        fn recover(
            &mut self,
            p: &mut Self::Parser<'_>,
            parsed_element: biome_parser::prelude::ParsedSyntax,
        ) -> biome_parser::parse_recovery::RecoveryResult {
            struct Recovery;

            impl biome_parser::parse_recovery::ParseRecovery for Recovery {
                type Kind = biome_l4g_syntax::L4gSyntaxKind;
                type Parser<'source> = $crate::parser::L4gParser<'source>;
                const RECOVERED_KIND: Self::Kind = $kind;

                fn is_at_recovered(&self, p: &mut Self::Parser<'_>) -> bool {
                    ($stop)(p)
                }
            }

            parsed_element.or_recover(p, &Recovery, $error)
        }
    };
}

/// A `recover` method for a list that ends at the first token that does not start an element: an element that is
/// absent ends the list, and the token is left to the statement around it.
macro_rules! recover_by_stopping {
    () => {
        fn recover(
            &mut self,
            _p: &mut Self::Parser<'_>,
            parsed_element: biome_parser::prelude::ParsedSyntax,
        ) -> biome_parser::parse_recovery::RecoveryResult {
            parsed_element
                .ok()
                .ok_or(biome_parser::parse_recovery::RecoveryError::AlreadyRecovered)
        }
    };
}

pub(crate) use recover_by_stopping;
pub(crate) use recover_into;
