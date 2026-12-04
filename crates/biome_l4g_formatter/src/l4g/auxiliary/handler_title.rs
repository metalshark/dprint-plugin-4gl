use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gHandlerTitle, L4gHandlerTitleFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gHandlerTitle;
impl FormatNodeRule<L4gHandlerTitle> for FormatL4gHandlerTitle {
    fn fmt_fields(&self, node: &L4gHandlerTitle, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gHandlerTitleFields {
            titled_token,
            value,
        } = node.as_fields();
        write!(f, [titled_token.ok().format(), value.ok().format()])
    }
}
