use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gArguments, L4gArgumentsFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gArguments;
impl FormatNodeRule<L4gArguments> for FormatL4gArguments {
    fn fmt_fields(&self, node: &L4gArguments, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gArgumentsFields {
            l_paren_token,
            arguments,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                arguments.format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
