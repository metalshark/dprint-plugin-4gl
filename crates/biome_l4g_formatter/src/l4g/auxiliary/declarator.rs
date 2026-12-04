use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDeclarator, L4gDeclaratorFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDeclarator;
impl FormatNodeRule<L4gDeclarator> for FormatL4gDeclarator {
    fn fmt_fields(&self, node: &L4gDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDeclaratorFields {
            name,
            size,
            dimensions,
            sized,
            using,
        } = node.as_fields();
        write!(
            f,
            [
                name.ok().format(),
                size.format(),
                dimensions.format(),
                sized.format(),
                using.format()
            ]
        )
    }
}
