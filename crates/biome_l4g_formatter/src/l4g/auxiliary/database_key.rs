use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDatabaseKey, L4gDatabaseKeyFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDatabaseKey;
impl FormatNodeRule<L4gDatabaseKey> for FormatL4gDatabaseKey {
    fn fmt_fields(&self, node: &L4gDatabaseKey, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDatabaseKeyFields {
            name_token,
            eq_token,
            value,
        } = node.as_fields();
        write!(
            f,
            [name_token.format(), eq_token.ok().format(), value.format()]
        )
    }
}
