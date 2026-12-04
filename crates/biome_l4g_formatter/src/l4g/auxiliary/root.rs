use crate::emit::finish;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gRoot, L4gRootFields};

/// The root writes the statements, then what follows the last of them: the comments before the end of the file and
/// the final newline. The byte-order mark is written with the first line (see `emit`).
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gRoot;

impl FormatNodeRule<L4gRoot> for FormatL4gRoot {
    fn fmt_fields(&self, node: &L4gRoot, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gRootFields {
            bom_token,
            statements,
            eof_token,
        } = node.as_fields();
        if let Some(bom) = bom_token {
            f.state_mut().track_token(&bom);
        }
        write!(f, [statements.format()])?;
        let eof = eof_token.ok();
        if let Some(eof) = &eof {
            f.state_mut().track_token(eof);
        }
        finish(f, eof.as_ref())
    }
}
