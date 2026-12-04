use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileSystemSourceClause, L4gFileSystemSourceClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileSystemSourceClause;
impl FormatNodeRule<L4gFileSystemSourceClause> for FormatL4gFileSystemSourceClause {
    fn fmt_fields(
        &self,
        node: &L4gFileSystemSourceClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gFileSystemSourceClauseFields {
            from_token,
            system,
            command,
        } = node.as_fields();
        write!(
            f,
            [
                from_token.ok().format(),
                system.ok().format(),
                command.ok().format()
            ]
        )
    }
}
