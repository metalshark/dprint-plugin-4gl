//! The layout of every line of a script, decided once, before the first node is written.
//!
//! What a token is written as (the blank before it, whether a fill breaks the line at it, the column of its
//! declaration) depends on the whole line it is in and on the lines around it: the columns of a run of declarations,
//! the blank between the groups of declarations of a unit. All of that is a function of the tree and the options, so
//! it is read here, from the tree, and the rules only look it up. Nothing the rules write changes it.

use crate::L4gFormatOptions;
use crate::alignment::align_run;
use crate::block::{first_line, in_oneline_if};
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
    fn add(&mut self, at: usize, planned: Planned) {
        match planned {
            Planned::Kept(range) => {
                self.kept.insert(at, range);
            }
            Planned::Lines { lines, .. } => self.add_lines(at, lines),
        }
    }

    fn add_lines(&mut self, at: usize, mut lines: Vec<WrittenLine>) {
        if lines.len() == 1 {
            for layout in lines.remove(0).layouts {
                let start = usize::from(layout.token.text_trimmed_range().start());
                self.layouts.insert(start, layout);
            }
        } else {
            self.splits.insert(at, lines);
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
            self.add(usize::from(first.text_trimmed_range().start()), planned);
        }
    }

    /// Plan statements in source order. Only a run of declarations needs to wait for
    /// later lines, whose column widths can change its alignment.
    fn list(&mut self, reads: &Reads, list: &L4gSyntaxNode) {
        let facts = reads.facts;
        let mut children = list.children().peekable();
        let list_start = children
            .peek()
            .map_or(0, |k| usize::from(k.text_trimmed_range().start()));
        let mut grouping = list
            .parent()
            .is_some_and(|p| p.kind() == L4G_SUBPROG_STATEMENT);
        let mut previous = None;
        let mut run = Vec::new();
        let mut run_key: Option<(usize, DeclClass)> = None;
        let mut sep_comment = false;
        let mut seen_keep = None;
        for kid in children {
            if kid.kind() == L4G_STATEMENT_SEPARATOR {
                if let Some(token) = kid.first_token() {
                    sep_comment |= !placed_comments(reads.comments, &token, true).is_empty();
                }
                continue;
            }
            let Some((first, last)) = first_line(&kid) else {
                self.finish_run(&mut run);
                run_key = None;
                continue;
            };
            let start = usize::from(first.text_trimmed_range().start());
            // A kept physical line may span several statements, even across lists.
            let kept = facts.kept_line_at(start).map(|line| line.start);
            if let Some(line_start) = kept
                && (line_start < list_start || seen_keep == kept)
            {
                continue;
            }
            seen_keep = kept;
            let layout = facts.shape.line_of(&first).unwrap_or_default();
            let plan = if facts.verbatim_at(start).is_none() {
                plan_line(
                    reads.options,
                    reads.comments,
                    facts,
                    &first,
                    &last,
                    layout.level,
                )
            } else {
                None
            };
            let class = plan.as_ref().and_then(Planned::class);
            let key = class
                .filter(|_| reads.options.align_declarations)
                .map(|c| (layout.level, c));
            // A comment or source blank starts a new run and supplies its own group break.
            let items_before = (grouping || key.is_some())
                && (sep_comment
                    || (reads.options.max_blank_lines > 0
                        && starts_line(&facts.source, start)
                        && blank_lines_above(&facts.source, start) > 0)
                    || !placed_comments(reads.comments, &first, true).is_empty());
            sep_comment = false;
            if grouping {
                if layout.offset() == 0 && previous.is_some() && previous != class && !items_before
                {
                    self.group_blanks.insert(start);
                }
                grouping = layout.offset() == 0 && class.is_some();
                previous = class;
            }
            if !run.is_empty() && (run_key != key || items_before) {
                self.finish_run(&mut run);
            }
            run_key = key;
            match plan {
                Some(Planned::Lines { lines, .. }) if key.is_some() => run.push((start, lines)),
                Some(plan) => self.add(start, plan),
                None => {}
            }
        }
        self.finish_run(&mut run);
    }

    fn finish_run(&mut self, run: &mut Vec<(usize, Vec<WrittenLine>)>) {
        if !run.is_empty() {
            align_run(run);
            for (start, lines) in run.drain(..) {
                self.add_lines(start, lines);
            }
        }
    }
}
