//! What the formatter reads about the whole script before it writes the first node: the source text, the names the
//! script declares, the source ranges that are written as they are and the shape of the blocks. Each is read once,
//! here. Nothing here lays out text.

use crate::L4gFormatOptions;
use crate::block::Shape;
use crate::declared_names::Declared;
use crate::ignore::ignore_ranges;
use crate::verbatim::{VerbatimRange, VerbatimSource};
use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken};
use biome_rowan::{Direction, WalkEvent};

#[derive(Debug, Default)]
pub(crate) struct Facts {
    /// The source with its trivia, copied once.
    pub source: String,
    pub declared: Declared,
    /// Every source range that is written as it is, built once: the ignore regions (`# dprint-ignore`,
    /// `# biome-ignore format:`) and the kept lines. Sorted and without overlaps; where a kept line meets an ignore
    /// region, the region stays and the line goes. Read it with `verbatim_at`.
    pub verbatim: Vec<VerbatimRange>,
    /// The source range of every outermost bogus node, in order. A token inside one belongs to a statement the parser
    /// could not read, which is kept as written.
    pub bogus: Vec<(usize, usize)>,
    /// The length in bytes of the byte-order mark the source starts with, `0` when it has none.
    pub bom_len: usize,
    /// The level of every line and where each label block ends.
    pub shape: Shape,
    /// The start of the first token that is part of a line: not the byte-order mark, a statement separator or the end
    /// of the file. Nothing is written before it but what stands above it.
    pub code_from: Option<usize>,
}

impl Facts {
    pub(crate) fn read(options: &L4gFormatOptions, root: &L4gSyntaxNode) -> Self {
        let source = root.text_with_trivia().to_string();
        let bom_len = if source.starts_with('\u{feff}') {
            '\u{feff}'.len_utf8()
        } else {
            0
        };
        let bogus = bogus_ranges(root);
        let shape = Shape::read(root);
        let verbatim = merge(
            ignore_ranges(root, &source, &options.ignore_comments, &shape),
            kept_lines(root, &bogus),
        );
        let code_from = root
            .descendants_tokens(Direction::Next)
            .find(|token| {
                token.kind() != UNICODE_BOM
                    && token.kind() != EOF
                    && token
                        .parent()
                        .is_none_or(|parent| parent.kind() != L4G_STATEMENT_SEPARATOR)
            })
            .map(|token| usize::from(token.text_trimmed_range().start()));
        Self {
            declared: Declared::collect(root),
            verbatim,
            bogus,
            bom_len,
            shape,
            code_from,
            source,
        }
    }

    /// Whether a line starts before the source offset `off`: something is written before what stands there.
    pub(crate) fn code_before(&self, off: usize) -> bool {
        self.code_from.is_some_and(|start| start < off)
    }

    /// The range written as it is that holds the source offset `off`: the one lookup every rule that keeps source
    /// as written goes through.
    pub(crate) fn verbatim_at(&self, off: usize) -> Option<&VerbatimRange> {
        // The list is sorted and does not overlap (see `merge`), so a binary search finds the one at `off`.
        let i = self.verbatim.partition_point(|r| r.end <= off);
        self.verbatim.get(i).filter(|r| r.start <= off)
    }

    /// The ignore region that holds `off`.
    pub(crate) fn ignored_at(&self, off: usize) -> Option<&VerbatimRange> {
        self.verbatim_at(off)
            .filter(|r| r.source == VerbatimSource::IgnoreRegion)
    }

    /// The kept line that holds `off`.
    pub(crate) fn kept_line_at(&self, off: usize) -> Option<&VerbatimRange> {
        self.verbatim_at(off)
            .filter(|r| r.source == VerbatimSource::KeptLine)
    }

    /// Whether the token that starts at the source offset `off` is inside a bogus node.
    pub(crate) fn in_bogus(&self, off: usize) -> bool {
        in_bogus(&self.bogus, off)
    }
}

/// The ignore regions and the kept lines as one sorted list. A region wins over a line it meets, because the
/// region is written first and then covers the line.
fn merge(regions: Vec<VerbatimRange>, lines: Vec<VerbatimRange>) -> Vec<VerbatimRange> {
    if regions.is_empty() {
        return lines;
    }
    if lines.is_empty() {
        return regions;
    }
    let mut merged = Vec::with_capacity(regions.len() + lines.len());
    let mut regions = regions.into_iter().peekable();
    for line in lines {
        // Both inputs are in source order. Only the next region can cover this line.
        while let Some(region) = regions.next_if(|region| region.end <= line.start) {
            merged.push(region);
        }
        if regions.peek().is_none_or(|region| region.start >= line.end) {
            merged.push(line);
        }
    }
    merged.extend(regions);
    merged
}

/// The range of each outermost bogus node, in source order. One walk of the tree that does not enter a bogus node.
fn bogus_ranges(root: &L4gSyntaxNode) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut walk = root.preorder();
    while let Some(event) = walk.next() {
        if let WalkEvent::Enter(node) = event
            && biome_rowan::SyntaxKind::is_bogus(&node.kind())
        {
            let range = node.text_range_with_trivia();
            out.push((usize::from(range.start()), usize::from(range.end())));
            walk.skip_subtree();
        }
    }
    out
}

/// Whether `off`, the start of a token, lies in one of the sorted `ranges`.
fn in_bogus(ranges: &[(usize, usize)], off: usize) -> bool {
    let i = ranges.partition_point(|(_, end)| *end <= off);
    ranges.get(i).is_some_and(|(start, _)| *start <= off)
}

/// One physical line while `kept_lines` reads the tokens of the script.
#[derive(Default)]
struct PhysicalLine {
    /// The line holds a statement separator `:`.
    colon: bool,
    /// The line holds a token of a bogus statement.
    bogus: bool,
    first: Option<L4gSyntaxToken>,
    last: Option<L4gSyntaxToken>,
}

impl PhysicalLine {
    /// The range the line is kept as written, from its first token to the end of its last token's trailing trivia.
    fn kept(self) -> Option<VerbatimRange> {
        let (first, last) = self.first.zip(self.last)?;
        (self.colon && self.bogus).then(|| VerbatimRange {
            start: usize::from(first.text_trimmed_range().start()),
            end: usize::from(last.text_range().end()),
            source: VerbatimSource::KeptLine,
        })
    }
}

/// The physical lines that hold a statement separator `:` and a bogus statement. The text after such a colon may be
/// prose, so the whole line is kept as written.
fn kept_lines(root: &L4gSyntaxNode, bogus_ranges: &[(usize, usize)]) -> Vec<VerbatimRange> {
    let mut out = Vec::new();
    let mut line = PhysicalLine::default();
    for token in root.descendants_tokens(Direction::Next) {
        if matches!(token.kind(), EOL | EOF) {
            out.extend(std::mem::take(&mut line).kept());
            continue;
        }
        line.colon |= token.kind() == COLON
            && token
                .parent()
                .is_some_and(|p| p.kind() == L4G_STATEMENT_SEPARATOR);
        line.bogus |= in_bogus(bogus_ranges, usize::from(token.text_range().start()));
        line.first.get_or_insert_with(|| token.clone());
        line.last = Some(token);
    }
    out.extend(line.kept());
    out
}

#[test]
fn ignore_regions_win_over_intersections_but_keep_adjacent_lines() {
    let region = |start, end| VerbatimRange {
        start,
        end,
        source: VerbatimSource::IgnoreRegion,
    };
    let line = |start, end| VerbatimRange {
        start,
        end,
        source: VerbatimSource::KeptLine,
    };
    let result = merge(
        vec![region(3, 7), region(10, 12), region(14, 15)],
        vec![
            line(0, 3),
            line(4, 5),
            line(6, 8),
            line(8, 9),
            line(9, 11),
            line(12, 13),
        ],
    );
    assert_eq!(
        result.iter().map(|r| (r.start, r.end)).collect::<Vec<_>>(),
        [(0, 3), (3, 7), (8, 9), (10, 12), (12, 13), (14, 15)]
    );
}
