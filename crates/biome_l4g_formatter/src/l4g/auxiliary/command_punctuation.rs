use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCommandPunctuation, L4gCommandPunctuationFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCommandPunctuation;
impl FormatNodeRule<L4gCommandPunctuation> for FormatL4gCommandPunctuation {
    fn fmt_fields(&self, node: &L4gCommandPunctuation, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCommandPunctuationFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
