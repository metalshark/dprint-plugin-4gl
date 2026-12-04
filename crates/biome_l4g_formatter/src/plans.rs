//! The layout of every line of a script, decided once, before the first node is written.
//!
//! What a token is written as (the blank before it, whether a fill breaks the line at it, the column of its
//! declaration) depends on the whole line it is in and on the lines around it: the columns of a run of declarations,
//! the blank between the groups of declarations of a unit. All of that is a function of the tree and the options, so
//! it is read here, from the tree, and the rules only look it up. Nothing the rules write changes it.

use crate::L4gFormatOptions;
use crate::alignment::align_run;
use crate::block::{Line, first_line, in_oneline_if};
use crate::comments::{L4gComments, placed_comments};
use crate::declarations::DeclClass;
use crate::facts::Facts;
use crate::line::{Layout, Planned, WrittenLine, plan_line};
use crate::source_lines::{blank_lines_above, starts_line};
use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken};
use rustc_hash::{FxHashMap, FxHashSet};
use std::ops::Range;

/// The layout of the lines of a script, by the offset of the first token of a line, or of a token.
#[derive(Debug, Default)]
pub(crate) struct Plans {
    /// How each token of a planned line is written, by the start of the token.
    layouts: FxHashMap<usize, Layout>,
    /// The lines of a declaration written one declarator per line, by the start of its first token.
    splits: FxHashMap<usize, Vec<WrittenLine>>,
    /// The source ranges of the lines the planner keeps as written, by the start of the line.
    kept: FxHashMap<usize, Range<usize>>,
    /// The lines a blank goes above, between the groups of the declarations of a unit, by the start of the line.
    group_blanks: FxHashSet<usize>,
}

/// What a plan reads: the options, the comments Biome placed and the facts of the script.
struct Reads<'a> {
    options: &'a L4gFormatOptions,
    comments: &'a L4gComments,
    facts: &'a Facts,
}

impl Plans {
    /// Plans every line of the script `root`.
    pub(crate) fn read(
        root: &L4gSyntaxNode,
        options: &L4gFormatOptions,
        comments: &L4gComments,
        facts: &Facts,
    ) -> Self {
        let reads = Reads {
            options,
            comments,
            facts,
        };
        let mut plans = Self::default();
        for node in root.descendants() {
            match node.kind() {
                L4G_STATEMENT_LIST if !in_oneline_if(&node) => plans.list(&reads, &node),
                L4G_ELSIF_CLAUSE
                | L4G_ELSE_CLAUSE
                | L4G_WHEN_CLAUSE
                | L4G_WHEN_DEFAULT_CLAUSE
                | L4G_NEXT_CLAUSE
                | L4G_UNTIL_CLAUSE => plans.clause(&reads, &node),
                // The `End` of a program unit and the `Commit` that closes a transaction start lines of their own.
                L4G_END_STATEMENT
                    if node
                        .parent()
                        .is_some_and(|p| p.kind() == L4G_SUBPROG_STATEMENT) =>
                {
                    plans.clause(&reads, &node);
                }
                L4G_DATABASE_STATEMENT
                    if node
                        .parent()
                        .is_some_and(|p| p.kind() == L4G_TRANSACTION_BLOCK)
                        && node
                            .prev_sibling()
                            .is_some_and(|s| s.kind() == L4G_STATEMENT_LIST) =>
                {
                    plans.clause(&reads, &node);
                }
                L4G_IF_STATEMENT => plans.closer(&reads, &node, ENDIF_KW),
                L4G_CASE_STATEMENT => plans.closer(&reads, &node, ENDCASE_KW),
                L4G_WHILE_STATEMENT => plans.closer(&reads, &node, WEND_KW),
                _ => {}
            }
        }
        plans
    }

    /// How the token that starts at `start` is written.
    pub(crate) fn layout(&self, start: usize) -> Option<&Layout> {
        self.layouts.get(&start)
    }

    /// The lines of the declaration whose first token starts at `start`, when it is written one declarator per line.
    pub(crate) fn split(&self, start: usize) -> Option<&[WrittenLine]> {
        self.splits.get(&start).map(Vec::as_slice)
    }

    /// The source range of the line that starts at `start`, when the planner keeps it as written.
    pub(crate) fn kept(&self, start: usize) -> Option<&Range<usize>> {
        self.kept.get(&start)
    }

    /// Whether a blank goes above the line that starts at `start`, between the groups of declarations.
    pub(crate) fn group_blank(&self, start: usize) -> bool {
        self.group_blanks.contains(&start)
    }

    /// Keeps what was planned for the line whose first token is `first`.
    fn add(&mut self, first: &L4gSyntaxToken, planned: Planned) {
        let at = usize::from(first.text_trimmed_range().start());
        match planned {
            Planned::Kept(range) => {
                self.kept.insert(at, range);
            }
            Planned::Lines { mut lines, .. } => {
                if lines.len() == 1 {
                    for layout in lines.remove(0).layouts {
                        let start = usize::from(layout.token.text_trimmed_range().start());
                        self.layouts.insert(start, layout);
                    }
                } else {
                    self.splits.insert(at, lines);
                }
            }
        }
    }

    /// Plans a clause, or the end of a unit or of a transaction: a line of its own at the level the shape gives it.
    fn clause(&mut self, reads: &Reads, node: &L4gSyntaxNode) {
        if in_oneline_if(node) {
            return;
        }
        if let Some((first, last)) = first_line(node) {
            self.line(reads, &first, &last);
        }
    }

    /// Plans the token that closes a block, which starts a line of its own.
    fn closer(
        &mut self,
        reads: &Reads,
        node: &L4gSyntaxNode,
        kind: biome_l4g_syntax::L4gSyntaxKind,
    ) {
        if in_oneline_if(node) {
            return;
        }
        let token = node
            .children_with_tokens()
            .filter_map(|child| child.into_token())
            .find(|token| token.kind() == kind);
        if let Some(token) = token {
            self.line(reads, &token, &token);
        }
    }

    /// Plans the line from `first` to `last` at the level the shape gives it.
    fn line(&mut self, reads: &Reads, first: &L4gSyntaxToken, last: &L4gSyntaxToken) {
        let level = reads
            .facts
            .shape
            .line_of(first)
            .map_or(0, |line| line.level);
        if let Some(planned) = plan_line(
            reads.options,
            reads.comments,
            reads.facts,
            first,
            last,
            level,
        ) {
            self.add(first, planned);
        }
    }

    /// Plans the lines of a statement list, and what the list knows about them: the blank between the groups of the
    /// declarations of a unit, and the columns of a run of declarations.
    fn list(&mut self, reads: &Reads, list: &L4gSyntaxNode) {
        let facts = reads.facts;
        let kids: Vec<L4gSyntaxNode> = list.children().collect();
        let firsts: Vec<Option<(L4gSyntaxToken, L4gSyntaxToken)>> =
            kids.iter().map(first_line).collect();
        let layouts: Vec<Line> = kids
            .iter()
            .zip(&firsts)
            .map(|(kid, first_line)| match first_line {
                Some((first, _)) if kid.kind() != L4G_STATEMENT_SEPARATOR => {
                    facts.shape.line_of(first).unwrap_or_default()
                }
                _ => Line::default(),
            })
            .collect();
        let unit = list
            .parent()
            .is_some_and(|p| p.kind() == L4G_SUBPROG_STATEMENT);
        let mut slots = plan_lines(reads, &kids, &firsts, &layouts);
        let blank_above = group_blanks(&slots, &layouts, unit);
        if reads.options.align_declarations {
            align_runs(&mut slots, &layouts);
        }
        for (i, kid) in kids.iter().enumerate() {
            if kid.kind() == L4G_STATEMENT_SEPARATOR {
                continue;
            }
            let Some((first, _)) = &firsts[i] else {
                continue;
            };
            if blank_above[i] {
                self.group_blanks
                    .insert(usize::from(first.text_trimmed_range().start()));
            }
            if let Some(planned) = slots[i].plan.take() {
                self.add(first, planned);
            }
        }
    }
}

/// What the list knows about one child before it writes any.
#[derive(Debug, Clone, Copy)]
enum Entry {
    /// Not a line of the list: a separator, or the rest of a line that is kept as written.
    Skip,
    /// A child with no line of its own: it ends a run of declarations.
    Break,
    /// A line. `items_before` is set when something is written above it (a comment or a blank of the source), which
    /// ends a run of declarations and stands in for the blank between groups.
    Line {
        class: Option<DeclClass>,
        items_before: bool,
    },
}

/// A child of the list and the plan of its line.
struct Slot {
    entry: Entry,
    plan: Option<Planned>,
}

impl Slot {
    fn of(entry: Entry) -> Self {
        Self { entry, plan: None }
    }
}

/// Plans the line of every child, once: the one place the lists call the planner. `firsts` holds the first and last
/// token of the line of each child (see `first_line`).
fn plan_lines(
    reads: &Reads,
    kids: &[L4gSyntaxNode],
    firsts: &[Option<(L4gSyntaxToken, L4gSyntaxToken)>],
    layouts: &[Line],
) -> Vec<Slot> {
    let comments = reads.comments;
    let facts = reads.facts;
    let max_blank = reads.options.max_blank_lines;
    let list_start = kids
        .first()
        .map_or(0, |k| usize::from(k.text_trimmed_range().start()));
    let mut sep_comment = false;
    let mut seen_keep: Option<usize> = None;
    let mut slots = Vec::with_capacity(kids.len());
    for (i, kid) in kids.iter().enumerate() {
        if kid.kind() == L4G_STATEMENT_SEPARATOR {
            if let Some(token) = kid.first_token() {
                sep_comment |= !placed_comments(comments, &token, true).is_empty();
            }
            slots.push(Slot::of(Entry::Skip));
            continue;
        }
        let Some((first, last)) = &firsts[i] else {
            slots.push(Slot::of(Entry::Break));
            continue;
        };
        let start = usize::from(first.text_trimmed_range().start());
        // The rest of a line that is kept as written, and that starts before this list or at an earlier statement
        // of it, belongs to that line.
        let kept = facts.kept_line_at(start).map(|line| line.start);
        if let Some(line_start) = kept
            && (line_start < list_start || seen_keep == kept)
        {
            slots.push(Slot::of(Entry::Skip));
            continue;
        }
        seen_keep = kept;
        let blanks = if starts_line(&facts.source, start) {
            blank_lines_above(&facts.source, start).min(max_blank)
        } else {
            0
        };
        let items_before =
            sep_comment || blanks > 0 || !placed_comments(comments, first, true).is_empty();
        sep_comment = false;
        // A line that is written as it is has no plan.
        let plan = facts
            .verbatim_at(start)
            .is_none()
            .then(|| {
                plan_line(
                    reads.options,
                    comments,
                    facts,
                    first,
                    last,
                    layouts[i].level,
                )
            })
            .flatten();
        let class = plan.as_ref().and_then(Planned::class);
        slots.push(Slot {
            entry: Entry::Line {
                class,
                items_before,
            },
            plan,
        });
    }
    slots
}

/// The blank between the groups of the declarations at the top of a unit. Returns, per child, whether a blank goes
/// above it.
fn group_blanks(slots: &[Slot], layouts: &[Line], unit: bool) -> Vec<bool> {
    let mut blank = vec![false; slots.len()];
    let mut prev_class: Option<DeclClass> = None;
    if !unit {
        return blank;
    }
    for (i, slot) in slots.iter().enumerate() {
        let Entry::Line {
            class,
            items_before,
        } = slot.entry
        else {
            continue;
        };
        if layouts[i].offset() != 0 {
            break;
        }
        match (class, prev_class) {
            (Some(c), Some(p)) if c != p => {
                blank[i] = !items_before;
                prev_class = Some(c);
            }
            (Some(c), _) => prev_class = Some(c),
            (None, Some(_)) => {
                blank[i] = !items_before;
                break;
            }
            (None, None) => break,
        }
    }
    blank
}

/// Aligns the columns of each run of consecutive declarations of one depth and class. Something written above a line
/// (`items_before`) starts a new run.
fn align_runs(slots: &mut [Slot], layouts: &[Line]) {
    let mut runs: Vec<Vec<&mut WrittenLine>> = Vec::new();
    let mut run_key: Option<(usize, DeclClass)> = None;
    for (slot, layout) in slots.iter_mut().zip(layouts) {
        match slot.entry {
            Entry::Skip => {}
            Entry::Break | Entry::Line { class: None, .. } => run_key = None,
            Entry::Line {
                class: Some(class),
                items_before,
            } => {
                if run_key != Some((layout.level, class)) || items_before {
                    runs.push(Vec::new());
                    run_key = Some((layout.level, class));
                }
                if let Some(Planned::Lines { lines, .. }) = &mut slot.plan
                    && let Some(run) = runs.last_mut()
                {
                    run.extend(lines.iter_mut());
                }
            }
        }
    }
    for mut run in runs {
        align_run(&mut run);
    }
}
