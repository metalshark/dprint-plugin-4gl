use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gTransactionBlock, L4gTransactionBlockFields};

/// `Trbegin ... Commit`: the statements inside are one level in, and the `Commit` or `Rollback` that closes the
/// transaction starts a line at the level of the `Trbegin`.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gTransactionBlock;
impl FormatNodeRule<L4gTransactionBlock> for FormatL4gTransactionBlock {
    fn fmt_fields(&self, node: &L4gTransactionBlock, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gTransactionBlockFields { begin, body, end } = node.as_fields();
        write!(f, [begin.ok().format(), indent(&body.format())])?;
        if let Some(end) = &end {
            node_line(f, end.syntax(), &mut |f| write!(f, [end.format()]))?;
        }
        Ok(())
    }
}
