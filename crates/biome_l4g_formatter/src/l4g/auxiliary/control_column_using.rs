use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlColumnUsing, L4gControlColumnUsingFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlColumnUsing;
impl FormatNodeRule<L4gControlColumnUsing> for FormatL4gControlColumnUsing {
    fn fmt_fields(&self, node: &L4gControlColumnUsing, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlColumnUsingFields {
            using_token,
            pattern,
        } = node.as_fields();
        write!(f, [using_token.ok().format(), pattern.ok().format()])
    }
}
