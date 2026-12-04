use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gParameters, L4gParametersFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gParameters;
impl FormatNodeRule<L4gParameters> for FormatL4gParameters {
    fn fmt_fields(&self, node: &L4gParameters, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gParametersFields {
            l_paren_token,
            parameters,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                parameters.format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
