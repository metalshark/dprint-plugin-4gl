use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gReadMode, L4gReadModeFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gReadMode;
impl FormatNodeRule<L4gReadMode> for FormatL4gReadMode {
    fn fmt_fields(&self, node: &L4gReadMode, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gReadModeFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
