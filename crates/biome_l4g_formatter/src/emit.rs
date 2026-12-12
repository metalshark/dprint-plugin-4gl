//! Writing lines: the state the per-node rules share while they write one script, and the rules for starting a line.
//!
//! The Biome printer owns the line ending, the indent and the final newline. This module decides what goes above a
//! line (the blank lines of the source, the comments that stand on lines of their own, the blank before an entry)
//! and writes it as IR: a `hard_line_break` between lines, literal line breaks for the blank lines, `indent` and
//! `dedent` for the depth of a line, and verbatim text for the regions kept as written.
//!
//! A blank line is a literal line break, which prints as many times as it is written (`empty_line` collapses a run
//! to one, which `maxBlankLines` forbids). What stands above a line is read from the comments Biome placed on it,
//! and written as it is read: the only thing carried from one piece to the next is the count of blank lines owed.

use crate::block::{Line, in_oneline_if};
use crate::comments::{
    FormatL4gLeadingComment, FormatL4gTrailingComments, mark_token_comments, placed_comments,
};
use crate::context::L4gFormatContext;
use crate::continuation::{AmpsAbove, Step, amps_above, text_continues};
use crate::line::{Before, Layout};
use crate::prelude::*;
use crate::source_lines::{blank_lines_above, split_lines, starts_line};
use biome_formatter::comments::SourceComment;
use biome_formatter::format_element::FormatElement;
use biome_formatter::format_element::tag::{DedentMode, Tag};
use biome_formatter::{Buffer, FormatRefWithRule, write};
use biome_l4g_syntax::L4gSyntaxKind::{COLON, EOL, L4G_STATEMENT_SEPARATOR};
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxNode, L4gSyntaxToken};
use std::ops::Range;

/// A comment that stands above the line it leads: the comment, as Biome's `Comments` placed it, and the blank lines
/// of the source above it.
#[derive(Debug, Clone)]
struct Above {
    comment: SourceComment<L4gLanguage>,
    blank_before: usize,
    header: bool,
}

impl Above {
    /// The source offset of the comment.
    fn offset(&self) -> usize {
        usize::from(self.comment.piece().text_range().start())
    }
}

/// What the last piece written was, which decides where the next comment goes and whether the next line needs a
/// blank above it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Last {
    /// A statement line, so an end-of-line comment can follow it.
    pub line: bool,
    /// That line already ends with a comment, so a later comment goes on a line of its own.
    pub comment: bool,
    /// That line was written as it is and continues onto the next (see `text_continues`): the next line needs a
    /// blank above it, or it joins.
    pub amp: bool,
}

/// The progress of one formatting run: the only state the rules keep. The layout (levels, blanks between groups, the
/// columns of a declaration) is read from the tree before the first node is written (see `block` and `plans`), so
/// what stays is what the order of writing decides: which source was already written as it is, and what the last
/// piece was.
#[derive(Debug, Clone, Default)]
pub(crate) struct EmitState {
    /// The source ranges already written as they are (ignore regions, kept lines and the lines of bogus
    /// statements), sorted. A region is written by the first thing that reaches it, so whether a token is silent
    /// depends on the order the rules run in.
    pub written: Vec<(usize, usize)>,
    pub last: Last,
}

impl EmitState {
    /// Records the source range `start..end` as written as it is.
    fn mark_written(&mut self, start: usize, end: usize) {
        let i = self.written.partition_point(|(_, e)| *e <= start);
        self.written.insert(i, (start, end));
    }
}

/// Whether the source at `off` was already written as it was (an ignore region, a kept line or a verbatim line).
pub(crate) fn is_silent(f: &L4gFormatter, off: usize) -> bool {
    let written = &f.context().state().written;
    let i = written.partition_point(|(_, e)| *e <= off);
    written.get(i).is_some_and(|(s, _)| *s <= off)
}

/// Writes `body` `by` levels in (positive) or out (negative) of the level the blocks around it give it: the lines a
/// transaction closed in a branch leaves out of their block (see `block`). The scopes are the tags the `indent` and
/// `dedent` builders write.
fn shifted(
    f: &mut L4gFormatter,
    by: isize,
    body: &mut dyn FnMut(&mut L4gFormatter) -> FormatResult<()>,
) -> FormatResult<()> {
    let (open, close) = if by > 0 {
        (Tag::StartIndent, Tag::EndIndent)
    } else {
        (
            Tag::StartDedent(DedentMode::Level),
            Tag::EndDedent(DedentMode::Level),
        )
    };
    for _ in 0..by.unsigned_abs() {
        f.write_element(FormatElement::Tag(open.clone()))?;
    }
    body(f)?;
    for _ in 0..by.unsigned_abs() {
        f.write_element(FormatElement::Tag(close.clone()))?;
    }
    Ok(())
}

/// The level and entry of the line that starts at `first`, as the shape of the script gives them.
pub(crate) fn line_of(f: &L4gFormatter, first: &L4gSyntaxToken) -> Line {
    let line = f.context().facts().shape.line_of(first);
    debug_assert!(line.is_some(), "every line a rule writes is in the shape");
    line.unwrap_or(Line {
        level: 0,
        printer: 0,
        entry: false,
    })
}

/// The ignore region that holds `off`, if it is not written yet.
fn unwritten_region(f: &L4gFormatter, off: usize) -> Option<(usize, usize)> {
    let region = f.context().facts().ignored_at(off)?;
    (!is_silent(f, region.start)).then_some((region.start, region.end))
}

/// How a comment above a line is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// In an ignore region that an earlier comment wrote: nothing to write.
    Written,
    /// In an ignore region that is not written yet: the region is written as it is.
    Region,
    /// A documentation comment that opens the output (the header), written as it stands in the source, from the
    /// root. It is the header wherever the source had it: the second pass reads the written file, where it stands
    /// first.
    Header,
    /// Any other comment above the line, at the indent of the line.
    Plain,
}

/// How each of the comments above a line is written, read in order. `lead` is what is written before them.
fn kinds(f: &L4gFormatter, above: &[Above], lead: &Lead) -> Vec<Kind> {
    let mut any = lead.any;
    let mut regions: Vec<usize> = Vec::new();
    above
        .iter()
        .map(|a| {
            if let Some(region) = f.context().facts().ignored_at(a.offset()) {
                if is_silent(f, region.start) || regions.contains(&region.start) {
                    return Kind::Written;
                }
                regions.push(region.start);
                any = true;
                return Kind::Region;
            }
            let header =
                a.header || (a.comment.piece().text().starts_with("#<") && !lead.started && !any);
            any = true;
            if header { Kind::Header } else { Kind::Plain }
        })
        .collect()
}

/// Where the blank line before an entry goes among `above`: right before the run of plain comments that ends them,
/// where the comments that lead the entry start, and never before a header comment. `preceded` is whether anything
/// is written above the first comment. `None` when nothing precedes the entry, or when a blank line already stands
/// above that run. It is a blank the formatter adds, so `maxBlankLines` does not cap it.
fn entry_blank_at(above: &[Above], kinds: &[Kind], max: usize, preceded: bool) -> Option<usize> {
    let mut at = above.len();
    for (i, (a, kind)) in above.iter().zip(kinds).enumerate().rev() {
        match kind {
            Kind::Written => {}
            Kind::Region | Kind::Header => return Some(at),
            Kind::Plain => {
                if a.blank_before.min(max) > 0 {
                    return None;
                }
                at = i;
            }
        }
    }
    preceded.then_some(at)
}

/// What stands above a line, written as it is read. A blank line is owed to the next thing written, and written
/// before it as a literal line break, which prints on an empty line and so keeps a run of blank lines whole.
struct Lead {
    /// Something was written before this line started: the output is past its first line. Every piece written starts
    /// a line of a statement, so this is whether any token comes before the line.
    started: bool,
    /// A piece is written for this line so far.
    written: bool,
    /// Something is written, or owed, for this line so far.
    any: bool,
    /// The blank lines owed to the next thing written.
    blanks: usize,
    /// A `:` after a `&` ends the statement above, and the line the `&` ends is written as it is: without a blank line
    /// the `&` would join the lines. One blank line is owed to the first thing written, even when `maxBlankLines`
    /// is 0.
    joins: bool,
}

impl Lead {
    /// Starts what stands above the thing that starts at the source offset `at`.
    fn new(f: &L4gFormatter, at: usize) -> Self {
        Self {
            started: f.context().facts().code_before(at),
            written: false,
            any: false,
            blanks: 0,
            joins: false,
        }
    }

    /// The next piece is the first of the output: no break goes before it.
    fn first(&self) -> bool {
        !self.started && !self.written
    }

    /// Owes the blank lines of the source, at most `maxBlankLines`, unless as many are owed already. Nothing is owed
    /// at the very start of the output.
    fn source_blanks(&mut self, f: &L4gFormatter, count: usize) {
        if !self.started && !self.any {
            return;
        }
        let owed = count.min(f.options().max_blank_lines);
        if owed > self.blanks {
            self.blanks = owed;
            self.any = true;
        }
    }

    /// Owes one more blank line, which the formatter adds itself.
    fn blank(&mut self) {
        self.blanks += 1;
        self.any = true;
    }

    /// The blank lines to write above the piece about to be written. A statement line or a comment below a line that
    /// ends with a `&` needs a blank above it, or the `&` joins them; lines written as they are (a region, a `&` of
    /// its own) continue it, or follow on their own.
    fn take(&mut self, f: &L4gFormatter, below_amp: bool) -> usize {
        if std::mem::take(&mut self.joins) && self.blanks == 0 {
            self.blanks = 1;
        }
        if below_amp && f.context().state().last.amp && self.blanks == 0 {
            self.blanks = 1;
        }
        self.any = true;
        std::mem::take(&mut self.blanks)
    }

    /// The `&` that stand on lines of their own above a line, after a blank line when something is written above.
    fn stray(&mut self, f: &mut L4gFormatter, amps: &AmpsAbove) -> FormatResult<()> {
        if amps.stray > 0 && self.started {
            self.blank();
        }
        for _ in 0..amps.stray {
            self.verbatim(f, "&")?;
        }
        Ok(())
    }

    /// A line written as it is in the source: no indent.
    fn verbatim(&mut self, f: &mut L4gFormatter, line: &str) -> FormatResult<()> {
        let blanks = self.take(f, false);
        let first = self.first();
        write!(
            f,
            [dedent_to_root(&format_with(|f: &mut L4gFormatter| {
                break_line(f, first, blanks)?;
                write!(f, [text_piece(line)])
            }))]
        )?;
        self.written = true;
        f.context_mut().state_mut().last = Last {
            amp: text_continues(line),
            ..Last::default()
        };
        Ok(())
    }

    /// The break before the statement line itself.
    fn line(&mut self, f: &mut L4gFormatter) -> FormatResult<()> {
        let blanks = self.take(f, true);
        break_line(f, self.first(), blanks)?;
        self.written = true;
        f.context_mut().state_mut().last = Last {
            line: true,
            ..Last::default()
        };
        Ok(())
    }

    /// A comment that stands on a line of its own above the line: after its blank lines, on a line of its own. The
    /// `header` comment is written from the root.
    fn comment(
        &mut self,
        f: &mut L4gFormatter,
        comment: &SourceComment<L4gLanguage>,
        header: bool,
    ) -> FormatResult<()> {
        let blanks = self.take(f, true);
        let first = self.first();
        if header {
            write!(
                f,
                [dedent_to_root(&format_with(|f: &mut L4gFormatter| {
                    break_line(f, first, blanks)?;
                    write!(f, [text_piece(comment.piece().text())])
                }))]
            )?;
        } else {
            break_line(f, first, blanks)?;
            write!(f, [format_comment(comment)])?;
        }
        self.written = true;
        f.context_mut().state_mut().last = Last::default();
        Ok(())
    }

    /// The ignore region that holds `off`, written as it is, unless it already is: the blank lines above it, then its
    /// lines.
    fn region(&mut self, f: &mut L4gFormatter, off: usize) -> FormatResult<()> {
        let Some((start, end)) = unwritten_region(f, off) else {
            return Ok(());
        };
        f.context_mut().state_mut().mark_written(start, end);
        let above = blank_lines_above(&f.context().facts().source, start);
        self.source_blanks(f, above);
        let facts = f.context().shared_facts();
        for line in split_lines(&facts.source[start..end]) {
            if line.is_empty() {
                self.blank();
            } else {
                self.verbatim(f, line)?;
            }
        }
        Ok(())
    }

    /// The comments that stand above a line, each after the blank lines of the source above it. `entry`: the line
    /// starts an entry, so a blank line goes before the comments that lead it (see `entry_blank_at`).
    fn above(&mut self, f: &mut L4gFormatter, above: Vec<Above>, entry: bool) -> FormatResult<()> {
        let kinds = kinds(f, &above, self);
        let blank_at = entry
            .then(|| {
                let preceded = self.started || self.any;
                entry_blank_at(&above, &kinds, f.options().max_blank_lines, preceded)
            })
            .flatten();
        for (i, (a, kind)) in above.iter().zip(&kinds).enumerate() {
            match kind {
                Kind::Written => {}
                Kind::Region => self.region(f, a.offset())?,
                Kind::Header | Kind::Plain => {
                    self.source_blanks(f, a.blank_before);
                    if blank_at == Some(i) && self.blanks == 0 {
                        self.blank();
                    }
                    self.comment(f, &a.comment, *kind == Kind::Header)?;
                }
            }
        }
        if blank_at == Some(above.len()) && self.blanks == 0 {
            self.blank();
        }
        Ok(())
    }
}

/// Writes `s` as it is.
pub(crate) fn text_piece(s: &str) -> impl Format<L4gFormatContext> + '_ {
    format_with(move |f: &mut L4gFormatter| write!(f, [text(s, None)]))
}

/// The break before a line, and `blanks` blank lines above it. The first line of the output has no break before it,
/// and starts with the byte-order mark the source had.
fn break_line(f: &mut L4gFormatter, first: bool, blanks: usize) -> FormatResult<()> {
    if first {
        if f.context().facts().bom_len > 0 {
            write!(f, [text("\u{feff}", None)])?;
        }
        return Ok(());
    }
    write!(f, [hard_line_break()])?;
    for _ in 0..blanks {
        write!(f, [literal_line_break_without_parent()])?;
    }
    if blanks > 0 {
        // A literal line break leaves the indent at the root; the hard break writes it back.
        write!(f, [hard_line_break()])?;
    }
    Ok(())
}

/// Writes `comment` as Biome's comment rule of the context does (`FormatL4gLeadingComment`).
pub(crate) fn format_comment(
    comment: &SourceComment<L4gLanguage>,
) -> impl Format<L4gFormatContext> + '_ {
    FormatRefWithRule::new(comment, FormatL4gLeadingComment)
}

/// The separator tokens (a line end or a `:` of a `StatementSeparator`) right before `token`, in source order.
fn separators_before(token: &L4gSyntaxToken) -> Vec<L4gSyntaxToken> {
    let mut out = Vec::new();
    let mut prev = token.prev_token();
    while let Some(p) = prev {
        let is_separator = matches!(p.kind(), COLON | EOL)
            && p.parent()
                .is_some_and(|n| n.kind() == L4G_STATEMENT_SEPARATOR);
        if !is_separator {
            break;
        }
        prev = p.prev_token();
        out.push(p);
    }
    out.reverse();
    out
}

/// The comments the line that starts at `first` owes (the end of the script counts as a line): those on the
/// separators before it, which ended the lines above or stand on lines of their own, then those of `first`.
///
/// Biome's `Comments` holds each comment on the node whose first or last token carries it; the line rules read the
/// ones on the tokens of the line they write. A comment that ends the line before is written at once; one that
/// stands on a line of its own is returned, to be written above the line.
fn comments_above(f: &mut L4gFormatter, first: &L4gSyntaxToken) -> FormatResult<Vec<Above>> {
    let comments = f.comments().clone();
    let mut above = Vec::new();
    for token in separators_before(first) {
        let start = usize::from(token.text_trimmed_range().start());
        let kept = f.context().facts().kept_line_at(start).copied();
        // A line kept as written holds its own comments; those above it are still written.
        let own = kept.is_none_or(|line| line.start == start);
        for comment in placed_comments(&comments, &token, true) {
            comment.mark_formatted();
            if own {
                place_comment(f, comment, &mut above)?;
            }
        }
        for comment in placed_comments(&comments, &token, false) {
            comment.mark_formatted();
            if kept.is_none() {
                place_comment(f, comment, &mut above)?;
            }
        }
    }
    for comment in placed_comments(&comments, first, true) {
        comment.mark_formatted();
        place_comment(f, comment, &mut above)?;
    }
    Ok(above)
}

/// A comment that stands on a line of its own waits in `above` for the line that follows; one that ends a line is
/// written at the end of the line before.
fn place_comment(
    f: &mut L4gFormatter,
    comment: &SourceComment<L4gLanguage>,
    above: &mut Vec<Above>,
) -> FormatResult<()> {
    let off = usize::from(comment.piece().text_range().start());
    let facts = f.context().facts();
    let waiting = |blank_before, header| Above {
        comment: comment.clone(),
        blank_before,
        header,
    };
    if facts.ignored_at(off).is_some() {
        above.push(waiting(0, false));
        return Ok(());
    }
    // A comment inside a line written as it is was written with the line.
    if is_silent(f, off) {
        return Ok(());
    }
    let facts = f.context().facts();
    if starts_line(&facts.source, off) {
        let header = off == facts.bom_len && comment.piece().text().starts_with("#<");
        above.push(waiting(blank_lines_above(&facts.source, off), header));
    } else if f.context().state().last.line && !f.context().state().last.comment && above.is_empty()
    {
        write!(f, [FormatL4gTrailingComments(&[comment])])?;
    } else {
        above.push(waiting(0, false));
    }
    Ok(())
}

/// How a line starts: what the caller then writes.
#[derive(Debug, PartialEq, Eq)]
enum Begun {
    /// The source was already written: write nothing.
    Silent,
    /// Write the tokens of the line, after the source range the line is kept as written, if it is kept.
    Write(Option<Range<usize>>),
}

/// Starts the line `line` whose first token is `first`: what stands above it, and its own break. `group_blank`: a
/// blank goes above the line (between the groups of the declarations of a unit).
fn begin_line(
    f: &mut L4gFormatter,
    first: &L4gSyntaxToken,
    line: Line,
    group_blank: bool,
) -> FormatResult<Begun> {
    let start = usize::from(first.text_trimmed_range().start());
    let above = comments_above(f, first)?;
    if is_silent(f, start) {
        return Ok(Begun::Silent);
    }
    let amps = amps_above(first);
    // The line starts inside an ignore region that is not written yet: the comments above it, or the line itself,
    // write the region, and nothing more is written for the line.
    let in_region = f.context().facts().ignored_at(start).is_some();
    // A line kept as written counts the blank lines above from its own first token, which may be the `:` before this
    // statement. A statement after a `:` has no blank lines above it.
    let kept = f.context().facts().kept_line_at(start).copied();
    let source_blanks = {
        let facts = f.context().facts();
        let probe = kept.map_or(start, |range| range.start);
        starts_line(&facts.source, probe).then(|| blank_lines_above(&facts.source, probe))
    };
    let max = f.options().max_blank_lines;
    let mut lead = Lead::new(f, start);
    lead.joins = amps.joins && !in_region;
    lead.stray(f, &amps)?;
    let entry = line.entry && !in_region && source_blanks.is_none_or(|count| count.min(max) == 0);
    lead.above(f, above, entry)?;
    if in_region {
        lead.region(f, start)?;
        return Ok(Begun::Silent);
    }
    if let Some(count) = source_blanks {
        lead.source_blanks(f, count);
    }
    if group_blank {
        lead.blank();
    }
    lead.line(f)?;
    Ok(Begun::Write(kept.map(|range| range.start..range.end)))
}

/// Starts a line and writes it: its break, the blank lines and comments above it, then `body`, which writes the
/// tokens of the line. `first` is the first token of the line; its plan is read from the plans of the script (see
/// `plans`).
pub(crate) fn line(
    f: &mut L4gFormatter,
    first: &L4gSyntaxToken,
    body: &mut dyn FnMut(&mut L4gFormatter) -> FormatResult<()>,
) -> FormatResult<()> {
    let shape = line_of(f, first);
    let at = usize::from(first.text_trimmed_range().start());
    let plans = f.context().plans();
    shifted(f, shape.offset(), &mut |f| {
        if let Begun::Write(kept) = begin_line(f, first, shape, plans.group_blank(at))?
            && let Some(range) = kept.or_else(|| plans.kept(at).cloned())
        {
            write_verbatim(f, range)?;
        }
        body(f)
    })
}

/// Writes the lines of a line kept as written, the source `range`: the first after the indent of the line, the rest as
/// they are.
fn write_verbatim(f: &mut L4gFormatter, range: Range<usize>) -> FormatResult<()> {
    let facts = f.context().shared_facts();
    let source = facts.source[range.clone()].trim_end();
    // The line may end with a comment, or with a `&`: nothing is written after it on the same line.
    let state = f.context_mut().state_mut();
    state.mark_written(range.start, range.end);
    state.last = Last {
        line: state.last.line,
        comment: true,
        amp: text_continues(&source[crate::source_lines::line_start_of(source, source.len())..]),
    };
    let mut rest = split_lines(source);
    if let Some(first) = rest.next() {
        write!(f, [text(first, None)])?;
    }
    let mut blanks = 0usize;
    for line in rest {
        if line.is_empty() {
            blanks += 1;
            continue;
        }
        write!(
            f,
            [dedent_to_root(&format_with(|f: &mut L4gFormatter| {
                break_line(f, false, blanks)?;
                write!(f, [text(line, None)])
            }))]
        )?;
        blanks = 0;
    }
    Ok(())
}

/// The end of the script: the comments that follow the last line are written, then the final newline.
pub(crate) fn finish(f: &mut L4gFormatter, eof: Option<&L4gSyntaxToken>) -> FormatResult<()> {
    let at = eof.map_or(usize::MAX, |eof| {
        usize::from(eof.text_trimmed_range().start())
    });
    let mut lead = Lead::new(f, at);
    if let Some(eof) = eof {
        let above = comments_above(f, eof)?;
        lead.stray(f, &amps_above(eof))?;
        lead.above(f, above, false)?;
    }
    if biome_formatter::FormatOptions::trailing_newline(f.options()).value() && !lead.first() {
        write!(f, [hard_line_break()])?;
    }
    Ok(())
}

/// Starts the line of a child node of a block (a clause, the end of a unit) and writes it with `body`.
pub(crate) fn node_line(
    f: &mut L4gFormatter,
    node: &biome_l4g_syntax::L4gSyntaxNode,
    body: &mut dyn FnMut(&mut L4gFormatter) -> FormatResult<()>,
) -> FormatResult<()> {
    match crate::block::first_line(node) {
        Some((first, _)) if !in_oneline_if(node) => line(f, &first, body),
        _ => body(f),
    }
}

/// Starts the line of a token that closes a block (`Endif`, `Wend`, `Endcase`) and writes the token.
pub(crate) fn closer(f: &mut L4gFormatter, token: &L4gSyntaxToken) -> FormatResult<()> {
    if token.parent().is_some_and(|node| in_oneline_if(&node)) {
        return write!(f, [token.format()]);
    }
    line(f, token, &mut |f| write!(f, [token.format()]))
}

/// Writes one step of the fills that wrap a statement, as Biome's `fill` builder writes an entry: the tags of an entry
/// around each item and each separator. The separator of an entry is its gap when the line does not break, and a
/// line break with the `&` of a continuation line when it does (`if_group_breaks` reads the mode the printer settles
/// for the separator).
fn write_step(f: &mut L4gFormatter, step: &Step) -> FormatResult<()> {
    let tag = |f: &mut L4gFormatter, tag| f.write_element(FormatElement::Tag(tag));
    match step {
        Step::Break { pad } => {
            let prefix = std::format!("&{}", " ".repeat(*pad));
            write!(f, [hard_line_break(), text(&prefix, None)])
        }
        Step::Open => {
            tag(f, Tag::StartFill)?;
            tag(f, Tag::StartEntry)
        }
        Step::Next { gap, pad } => {
            let prefix = std::format!("&{}", " ".repeat(*pad));
            tag(f, Tag::EndEntry)?;
            tag(f, Tag::StartEntry)?;
            match gap.as_str() {
                " " => write!(f, [soft_line_break_or_space()])?,
                "" => write!(f, [soft_line_break()])?,
                gap => write!(
                    f,
                    [if_group_fits_on_line(&text(gap, None)), soft_line_break()]
                )?,
            }
            write!(f, [if_group_breaks(&text(&prefix, None))])?;
            tag(f, Tag::EndEntry)?;
            tag(f, Tag::StartEntry)
        }
    }
}

/// Writes one token of a planned line: the steps of the fills that start at it, the blank before it, its text, then
/// the end of the fills that end with it.
pub(crate) fn write_layout(f: &mut L4gFormatter, layout: &Layout) -> FormatResult<()> {
    for step in &layout.steps {
        write_step(f, step)?;
    }
    match &layout.before {
        Before::Nothing => {}
        Before::Space => write!(f, [space()])?,
        Before::Raw(gap) => write!(f, [text(gap, None)])?,
        Before::Pad(n) => write!(f, [text(&" ".repeat(*n), None)])?,
    }
    let word = crate::case::token_text(&layout.token, f.options(), &f.context().facts().declared);
    debug_assert_eq!(
        crate::continuation::display_width(&word),
        crate::continuation::display_width(layout.token.text_trimmed()),
        "the case of a word never changes its width, which the planner measures from the source"
    );
    write!(f, [text(&word, None)])?;
    for _ in 0..layout.close {
        f.write_element(FormatElement::Tag(Tag::EndEntry))?;
        f.write_element(FormatElement::Tag(Tag::EndFill))?;
    }
    Ok(())
}

/// Writes the declaration `node` one declarator per line (`splitDeclarations`) when the plan splits it, and says
/// whether it did. The planned lines are written as text, and the tokens of the statement are marked as written
/// with them, because a declaration keyword is written once per line.
pub(crate) fn write_split(f: &mut L4gFormatter, node: &L4gSyntaxNode) -> FormatResult<bool> {
    let plans = f.context().plans();
    let Some(groups) = node
        .first_token()
        .and_then(|first| plans.split(usize::from(first.text_trimmed_range().start())))
    else {
        return Ok(false);
    };
    skip_written(f, node);
    for (k, group) in groups.iter().enumerate() {
        if k > 0 {
            write!(f, [hard_line_break()])?;
        }
        for layout in &group.layouts {
            write_layout(f, layout)?;
        }
    }
    // The comments that end the declaration end its last line.
    if let Some(last) = node.last_token() {
        let comments = f.comments().clone();
        let trailing = placed_comments(&comments, &last, false);
        write!(f, [FormatL4gTrailingComments(&trailing)])?;
    }
    Ok(true)
}

/// Marks a node whose source was written as it is: its tokens and comments are done.
pub(crate) fn skip_written(f: &mut L4gFormatter, node: &L4gSyntaxNode) {
    for descendant in node.descendants() {
        f.comments().mark_suppression_checked(&descendant);
    }
    for token in node.descendants_tokens(biome_rowan::Direction::Next) {
        f.state_mut().track_token(&token);
        mark_token_comments(f, &token);
    }
}

/// An ignore region may start at `off` (a token, or a comment in front of one): if it is not written yet, it is
/// written.
pub(crate) fn emit_region(f: &mut L4gFormatter, off: usize) -> FormatResult<()> {
    Lead::new(f, off).region(f, off)
}
