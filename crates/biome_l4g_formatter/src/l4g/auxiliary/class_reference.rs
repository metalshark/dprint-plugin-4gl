use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gClassReference, L4gClassReferenceFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gClassReference;
impl FormatNodeRule<L4gClassReference> for FormatL4gClassReference {
    fn fmt_fields(&self, node: &L4gClassReference, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gClassReferenceFields {
            l_brack_token,
            prefix,
            alias,
            r_brack_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_brack_token.ok().format(),
                prefix.format(),
                alias.format(),
                r_brack_token.ok().format()
            ]
        )
    }
}
