//! The formatter of the Sage 4GL language, built as a Biome formatter: the facts and plans of a script are read from
//! its tree first (`facts`, `block`, `plans`), then the per-node rules and the token rule write the IR, line by line
//! (`emit`), and Biome's printer prints it.

#![deny(clippy::use_self)]

mod alignment;
mod block;
mod case;
mod comments;
pub mod context;
mod continuation;
mod cst;
mod declarations;
mod declared_names;
mod emit;
mod facts;
mod generated;
mod ignore;
mod l4g;
mod line;
mod plans;
mod prelude;
mod source_lines;
mod spacing;
mod verbatim;

use crate::comments::{L4gCommentStyle, placed_comments};
pub(crate) use crate::context::L4gFormatContext;
pub use crate::context::{
    ClassCase, FunctionCase, IdentifierCase, KeywordCase, L4gFormatOptions, L4gIgnoreComments,
};
use crate::cst::FormatL4gSyntaxNode;
use crate::facts::Facts;
use crate::plans::Plans;
use crate::verbatim::format_bogus_node;
// The option types of Biome's formatter that `L4gFormatOptions` is built from, so a host reads and writes them
// without depending on `biome_formatter` itself.
use biome_formatter::Formatted;
use biome_formatter::comments::Comments;
use biome_formatter::rowan::prelude::*;
use biome_formatter::trivia::{FormatToken, format_skipped_token_trivia};
use biome_formatter::{
    FormatContext, FormatLanguage, FormatOwnedWithRule, FormatRefWithRule, TransformSourceMap,
    write,
};
pub use biome_formatter::{IndentStyle, IndentWidth, LineEnding, LineWidth, TrailingNewline};
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxNode, L4gSyntaxToken};
use biome_rowan::{AstNode, SyntaxToken};

/// Used to get an object that knows how to format this object.
pub(crate) trait AsFormat<Context> {
    type Format<'a>: biome_formatter::Format<Context>
    where
        Self: 'a;

    /// Returns an object that is able to format this object.
    fn format(&self) -> Self::Format<'_>;
}

/// Implement [AsFormat] for references to types that implement [AsFormat].
impl<T, C> AsFormat<C> for &T
where
    T: AsFormat<C>,
{
    type Format<'a>
        = T::Format<'a>
    where
        Self: 'a;

    fn format(&self) -> Self::Format<'_> {
        AsFormat::format(&**self)
    }
}

/// Implement [AsFormat] for [SyntaxResult] where `T` implements [AsFormat].
///
/// Useful to format mandatory AST fields without having to unwrap the value first.
impl<T, C> AsFormat<C> for biome_rowan::SyntaxResult<T>
where
    T: AsFormat<C>,
{
    type Format<'a>
        = biome_rowan::SyntaxResult<T::Format<'a>>
    where
        Self: 'a;

    fn format(&self) -> Self::Format<'_> {
        match self {
            Ok(value) => Ok(value.format()),
            Err(err) => Err(*err),
        }
    }
}

/// Implement [AsFormat] for [Option] when `T` implements [AsFormat]
///
/// Allows you to call format on optional AST fields without having to unwrap the field first.
impl<T, C> AsFormat<C> for Option<T>
where
    T: AsFormat<C>,
{
    type Format<'a>
        = Option<T::Format<'a>>
    where
        Self: 'a;

    fn format(&self) -> Self::Format<'_> {
        self.as_ref().map(|value| value.format())
    }
}

/// Used to convert this object into an object that can be formatted.
///
/// The difference to [AsFormat] is that this trait takes ownership of `self`.
pub(crate) trait IntoFormat<Context> {
    type Format: biome_formatter::Format<Context>;

    fn into_format(self) -> Self::Format;
}

impl<T, Context> IntoFormat<Context> for biome_rowan::SyntaxResult<T>
where
    T: IntoFormat<Context>,
{
    type Format = biome_rowan::SyntaxResult<T::Format>;

    fn into_format(self) -> Self::Format {
        self.map(IntoFormat::into_format)
    }
}

/// Implement [IntoFormat] for [Option] when `T` implements [IntoFormat]
///
/// Allows you to call format on optional AST fields without having to unwrap the field first.
impl<T, Context> IntoFormat<Context> for Option<T>
where
    T: IntoFormat<Context>,
{
    type Format = Option<T::Format>;

    fn into_format(self) -> Self::Format {
        self.map(IntoFormat::into_format)
    }
}

/// Formatting specific [Iterator] extensions
pub(crate) trait FormattedIterExt {
    /// Converts every item to an object that knows how to format it.
    fn formatted<Context>(self) -> FormattedIter<Self, Self::Item, Context>
    where
        Self: Iterator + Sized,
        Self::Item: IntoFormat<Context>,
    {
        FormattedIter {
            inner: self,
            options: std::marker::PhantomData,
        }
    }
}

impl<I> FormattedIterExt for I where I: std::iter::Iterator {}

pub(crate) struct FormattedIter<Iter, Item, Context>
where
    Iter: Iterator<Item = Item>,
{
    inner: Iter,
    options: std::marker::PhantomData<Context>,
}

impl<Iter, Item, Context> std::iter::Iterator for FormattedIter<Iter, Item, Context>
where
    Iter: Iterator<Item = Item>,
    Item: IntoFormat<Context>,
{
    type Item = Item::Format;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.inner.next()?.into_format())
    }
}

impl<Iter, Item, Context> std::iter::FusedIterator for FormattedIter<Iter, Item, Context>
where
    Iter: std::iter::FusedIterator<Item = Item>,
    Item: IntoFormat<Context>,
{
}

impl<Iter, Item, Context> std::iter::ExactSizeIterator for FormattedIter<Iter, Item, Context>
where
    Iter: Iterator<Item = Item> + std::iter::ExactSizeIterator,
    Item: IntoFormat<Context>,
{
}

pub(crate) type L4gFormatter<'buf> = Formatter<'buf, L4gFormatContext>;

/// Format a [L4gSyntaxNode]
///
/// The comments are not written by the node rules. `L4gCommentStyle::place_comment` places each comment once, on the
/// node or token that owns it (see `comments`), and the formatter reads the placement from Biome's `Comments`: the
/// line rules write the comments that stand on lines of their own (see `emit::comments_above`), and the token rule
/// writes the ones that end a line or sit in the middle of one. Every comment is written by the comment rule of the
/// context. A node rule writes its fields, in order.
pub(crate) trait FormatNodeRule<N>
where
    N: AstNode<Language = L4gLanguage>,
{
    fn fmt(&self, node: &N, f: &mut L4gFormatter) -> FormatResult<()> {
        // Biome keeps a suppressed node as written (`is_suppressed`, then `format_suppressed_node`). Here a
        // suppression comment (`# biome-ignore format: reason`) keeps source as written through the ignore regions
        // (see `ignore`), which also read the dprint comments and end a region where the language does: at a block, an
        // entry or a matching `-end` comment. The comment of an own line is placed on the separator before the
        // statement, not on the statement, so no rule can ask `is_suppressed` of the node. Biome's debug check that
        // every node was asked still needs an answer, so the request is marked as checked.
        f.comments().mark_suppression_checked(node.syntax());
        self.fmt_fields(node, f)
    }

    fn fmt_fields(&self, node: &N, f: &mut L4gFormatter) -> FormatResult<()>;
}

/// Rule for formatting bogus nodes: a bogus node is written as it is in the source.
pub(crate) trait FormatBogusNodeRule<N>
where
    N: AstNode<Language = L4gLanguage>,
{
    fn fmt(&self, node: &N, f: &mut L4gFormatter) -> FormatResult<()> {
        // A bogus node inside a line that was written as it is has been written with that line.
        let written = node.syntax().first_token().is_some_and(|t| {
            crate::emit::is_silent(f, usize::from(t.text_trimmed_range().start()))
        });
        if written {
            crate::emit::skip_written(f, node.syntax());
            return Ok(());
        }
        format_bogus_node(node.syntax()).fmt(f)
    }
}

/// Format implementation specific to L4g tokens.
///
/// A token is written as the line it is in was planned (see `line`): the blank before it, its text, and the comments
/// that stand against it. A token that was written as part of a larger region (an ignore region, a kept line) writes
/// nothing.
#[derive(Debug, Default)]
pub(crate) struct FormatL4gSyntaxToken;

impl FormatRule<SyntaxToken<L4gLanguage>> for FormatL4gSyntaxToken {
    type Context = L4gFormatContext;

    fn fmt(&self, token: &L4gSyntaxToken, f: &mut Formatter<Self::Context>) -> FormatResult<()> {
        f.state_mut().track_token(token);
        let start = token.text_trimmed_range().start();
        let comments = f.comments().clone();
        let leading = placed_comments(&comments, token, true);
        // An ignore region that starts at this token, or at a comment in front of it, is written now.
        let region_starts = std::iter::once(usize::from(start)).chain(
            leading
                .iter()
                .map(|c| usize::from(c.piece().text_range().start())),
        );
        for off in region_starts {
            crate::emit::emit_region(f, off)?;
        }
        let silent = crate::emit::is_silent(f, usize::from(start));
        let plans = f.context().plans();
        let layout = plans.layout(usize::from(start));
        let trailing = placed_comments(&comments, token, false);
        for comment in leading.iter().chain(trailing.iter()) {
            comment.mark_formatted();
        }
        if silent {
            return Ok(());
        }
        let Some(layout) = layout else {
            return write!(f, [text(token.text_trimmed(), None)]);
        };
        // A comment in the middle of a line ends the line before it, then a continuation line starts.
        if !layout.first {
            for comment in &leading {
                write!(
                    f,
                    [
                        crate::emit::text_piece("  "),
                        crate::emit::format_comment(comment)
                    ]
                )?;
            }
        }
        crate::emit::write_layout(f, layout)?;
        write!(f, [crate::comments::FormatL4gTrailingComments(&trailing)])
    }
}

impl FormatToken<L4gLanguage, L4gFormatContext> for FormatL4gSyntaxToken {
    fn format_skipped_token_trivia(
        &self,
        token: &L4gSyntaxToken,
        f: &mut Formatter<L4gFormatContext>,
    ) -> FormatResult<()> {
        format_skipped_token_trivia(token).fmt(f)
    }
}

impl AsFormat<L4gFormatContext> for L4gSyntaxToken {
    type Format<'a> = FormatRefWithRule<'a, Self, FormatL4gSyntaxToken>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatL4gSyntaxToken)
    }
}

impl IntoFormat<L4gFormatContext> for L4gSyntaxToken {
    type Format = FormatOwnedWithRule<Self, FormatL4gSyntaxToken>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatL4gSyntaxToken)
    }
}

#[derive(Debug)]
struct L4gFormatLanguage {
    options: L4gFormatOptions,
}

impl FormatLanguage for L4gFormatLanguage {
    type SyntaxLanguage = L4gLanguage;
    type Context = L4gFormatContext;
    type FormatRule = FormatL4gSyntaxNode;

    fn options(&self) -> &<Self::Context as FormatContext>::Options {
        &self.options
    }

    fn create_context(
        self,
        root: &L4gSyntaxNode,
        source_map: Option<TransformSourceMap>,
        _delegate_fmt_embedded_nodes: bool,
    ) -> Self::Context {
        let comments = Comments::from_node(root, &L4gCommentStyle::default(), source_map.as_ref());
        let facts = Facts::read(&self.options, root);
        let plans = Plans::read(root, &self.options, &comments, &facts);
        L4gFormatContext::new(self.options, comments, facts, plans)
    }
}

/// Formats a L4g syntax tree, as Biome's `format_node` does for its languages (`print` on the result gives the
/// text).
///
/// It formats whatever the tree holds, including bogus nodes. Whether a file that did not parse cleanly is
/// formatted at all is the caller's decision, because only the caller holds the parse result: a host returns such
/// a file unchanged unless its user asked otherwise (as Biome does not format a file with syntax errors).
/// The options hold the line ending and trailing newline already settled (see [`L4gFormatOptions`]).
///
/// Biome's `format_range` and `format_sub_tree` are not provided: they need a layout that can start in the middle
/// of a file, and no host calls them yet.
pub fn format_node(
    options: L4gFormatOptions,
    root: &L4gSyntaxNode,
) -> FormatResult<Formatted<L4gFormatContext>> {
    biome_formatter::format_node(root, L4gFormatLanguage { options }, false)
}

/// Formats a L4g syntax tree and returns the text: [`format_node`], printed.
pub fn format(options: L4gFormatOptions, root: &L4gSyntaxNode) -> FormatResult<String> {
    Ok(format_node(options, root)?.print()?.into_code())
}

#[cfg(test)]
mod tests {
    use crate::context::L4gFormatOptions;
    use crate::{LineWidth, format};
    use biome_l4g_parser::parse_l4g;

    #[test]
    fn smoke_test() {
        let parse = parse_l4g("local integer i\nif i=1 : i=2 : endif\n");
        let code = format(L4gFormatOptions::default(), &parse.syntax()).unwrap();
        assert_eq!(code, "Local Integer i\nIf i = 1\n  i = 2\nEndif\n");
    }

    fn format_at(width: u16, source: &str) -> String {
        let options = L4gFormatOptions {
            line_width: LineWidth::try_from(width).unwrap(),
            ..L4gFormatOptions::default()
        };
        format(options, &parse_l4g(source).syntax()).unwrap()
    }

    /// A statement that is too long is a `fill` of its arguments: as many as fit go on a line, and the rest go on
    /// `&` lines that start in the column after the opening parenthesis.
    #[test]
    fn a_long_call_packs_its_arguments_and_continues_after_the_parenthesis() {
        assert_eq!(
            format_at(20, "X = Foo(AAAA, BBBB, CCCC)\n"),
            "X = Foo(AAAA, BBBB,\n&       CCCC)\n"
        );
        assert_eq!(
            format_at(40, "X = Foo(AAAA, BBBB, CCCC)\n"),
            "X = Foo(AAAA, BBBB, CCCC)\n"
        );
    }

    /// An argument that is a call too long for its line breaks at its own commas, in the same column.
    #[test]
    fn a_nested_call_breaks_at_its_own_commas() {
        assert_eq!(
            format_at(16, "X = F(G(aaaa, bbbb, cccc), dd)\n"),
            "X = F(G(aaaa,\n&     bbbb,\n&     cccc),\n&     dd)\n"
        );
    }

    /// A long argument list packs greedily, each line within the width.
    #[test]
    fn a_long_argument_list_packs_within_the_width() {
        let args: Vec<String> = (0..20_000).map(|i| std::format!("A{i}")).collect();
        let code = format_at(80, &std::format!("Call F({})\n", args.join(", ")));
        let lines: Vec<&str> = code.lines().collect();
        assert!(lines.len() > 1000);
        for line in lines {
            assert!(line.chars().count() <= 80, "{line}");
        }
    }

    /// The IR is a function of the tree, the options and the progress the rules keep (`EmitState`, the one thing that
    /// changes while the rules run): formatting the whole tree a second time from the state the first one started in
    /// writes the same document. A `group` or a `best_fitting` that made a rule run twice would therefore see the
    /// same content twice, and nothing a rule writes depends on a layout flag it set itself.
    #[test]
    fn formatting_twice_from_the_same_state_writes_the_same_document() {
        use crate::AsFormat;
        use biome_formatter::prelude::Formatter;
        use biome_formatter::{Buffer as _, FormatLanguage, FormatState, VecBuffer};
        let source = "\u{feff}# doc\nSubprog A(B)\n  Local Integer X, Y\n  Local Char Z(10)\n  Trbegin [BPC]\n  \
                      If B : X = 1 : Endif\n  Call Foo(AAAAAAAAAAAAAAAAAAAA, BBBBBBBBBBBBBBBBBBBB, CCCCCCCCCCCCCCCCCCC, \
                      DDDDDDDDDDDDDDDDDDDD, EEEEEEEEEEEEEEEEEEEE) # tail\n  # dprint-ignore\n  Y   =   2\n$LABEL\n  \
                      Commit\n  X = 3 : junk words\nEnd\n";
        let root = parse_l4g(source).syntax();
        let language = super::L4gFormatLanguage {
            options: L4gFormatOptions::default(),
        };
        let mut state = FormatState::new(language.create_context(&root, None, false));
        let snapshot = state.snapshot();
        let progress = state.context().state().clone();
        let write = |state: &mut FormatState<crate::L4gFormatContext>| {
            let mut buffer = VecBuffer::new(state);
            let mut f = Formatter::new(&mut buffer);
            biome_formatter::write!(f, [root.format()]).unwrap();
            buffer.into_vec()
        };
        let first = write(&mut state);
        state.restore_snapshot(snapshot);
        *state.context_mut().state_mut() = progress;
        let second = write(&mut state);
        assert!(first.len() > 100);
        assert_eq!(first, second);
    }

    /// `format_node` is Biome's entry point: its result prints to the text `format` returns.
    #[test]
    fn format_node_prints_what_format_returns() {
        let parse = parse_l4g("local integer i\n");
        let formatted = crate::format_node(L4gFormatOptions::default(), &parse.syntax()).unwrap();
        let code = formatted.print().unwrap().into_code();
        assert_eq!(
            code,
            format(L4gFormatOptions::default(), &parse.syntax()).unwrap()
        );
    }
}
