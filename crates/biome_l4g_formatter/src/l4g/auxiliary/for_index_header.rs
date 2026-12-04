use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForIndexHeader, L4gForIndexHeaderFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForIndexHeader;
impl FormatNodeRule<L4gForIndexHeader> for FormatL4gForIndexHeader {
    fn fmt_fields(&self, node: &L4gForIndexHeader, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForIndexHeaderFields {
            variable,
            eq_token,
            start,
            to,
            step,
        } = node.as_fields();
        write!(
            f,
            [
                variable.ok().format(),
                eq_token.ok().format(),
                start.ok().format(),
                to.format(),
                step.format()
            ]
        )
    }
}
