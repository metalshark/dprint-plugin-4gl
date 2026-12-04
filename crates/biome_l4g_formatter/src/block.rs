//! Blocks: what the tree says about the lines of a script, read by the rules that write them.
//!
//! The block nodes (an `If`, a label and its body, a transaction) write their bodies one level in. What the tree does
//! not say is the level of a line inside a body: a transaction closed in a branch (`Commit` inside an `If`) ends
//! before the block that holds it does, so the lines after it stand one level out. The statements of a script are
//! read once, in order, with the open label and transactions as state, and the level of every line is kept in a
//! [`Shape`]; a rule that writes a line looks it up, and writes the difference to the level its block gave it.

use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken};
use rustc_hash::FxHashMap;

/// `If c Then a : b`: the whole statement is one line.
pub(crate) fn is_oneline_if(node: &L4gSyntaxNode) -> bool {
    if node.kind() != L4G_IF_STATEMENT {
        return false;
    }
    let mut has_then = false;
    let mut has_endif = false;
    let mut body_first_is_eol = false;
    let mut body_non_empty = false;
    for child in node.children_with_tokens() {
        match child.kind() {
            THEN_KW => has_then = true,
            ENDIF_KW => has_endif = true,
            L4G_STATEMENT_LIST => {
                if let Some(n) = child.as_node()
                    && let Some(first) = n.first_child()
                {
                    body_non_empty = true;
                    body_first_is_eol = first.kind() == L4G_STATEMENT_SEPARATOR
                        && first.first_token().is_some_and(|t| t.kind() == EOL);
                }
            }
            _ => {}
        }
    }
    has_then && !has_endif && body_non_empty && !body_first_is_eol
}

/// Whether `node` is, or is inside, a statement written on one line (`If c Then a : b`): no line starts inside.
pub(crate) fn in_oneline_if(node: &L4gSyntaxNode) -> bool {
    node.ancestors().any(|n| is_oneline_if(&n))
}

/// The first and last token of the first line of `node`: all of it for a statement that is one line, the header (up
/// to the body) for a block.
pub(crate) fn first_line(node: &L4gSyntaxNode) -> Option<(L4gSyntaxToken, L4gSyntaxToken)> {
    let first = node.first_token()?;
    let oneline = is_oneline_if(node);
    let body = node
        .children()
        .find(|c| c.kind() == L4G_STATEMENT_LIST)
        .filter(|_| !oneline);
    let last = match body {
        Some(list) => match list.prev_sibling_or_token()? {
            biome_rowan::NodeOrToken::Token(token) => Some(token),
            biome_rowan::NodeOrToken::Node(node) => node.last_token(),
        },
        None => node.last_token(),
    }?;
    // The line end that closes a one line statement belongs to the separator, not to the line.
    let mut last = last;
    while matches!(last.kind(), EOL | EOF) && last != first {
        last = last.prev_token()?;
    }
    Some((first, last))
}

/// Where one line is written.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Line {
    /// The level of the line (the number of `indent` scopes it is written in).
    pub level: usize,
    /// The level the blocks around it give it, before any change a transaction makes.
    pub printer: usize,
    /// The line opens an entry: a `Subprog`, `Funprog` or label outside every block.
    pub entry: bool,
}

impl Line {
    /// How many levels out (negative) or in (positive) of its block the line stands.
    pub(crate) fn offset(self) -> isize {
        self.level as isize - self.printer as isize
    }
}

/// The lines of a script, by the offset of their first token, and where each label block ends.
#[derive(Debug, Default)]
pub(crate) struct Shape {
    lines: FxHashMap<usize, Line>,
    label_ends: FxHashMap<usize, usize>,
}

impl Shape {
    /// Reads the shape of the script `root`.
    pub(crate) fn read(root: &L4gSyntaxNode) -> Self {
        let mut shape = Self::default();
        if let Some(list) = root.children().find(|n| n.kind() == L4G_STATEMENT_LIST) {
            shape.fresh(&list, 0);
        }
        shape
    }

    /// The line whose first token is `first`.
    pub(crate) fn line_of(&self, first: &L4gSyntaxToken) -> Option<Line> {
        let start = usize::from(first.text_trimmed_range().start());
        self.lines.get(&start).copied()
    }

    /// The start of every entry, sorted.
    pub(crate) fn entry_starts(&self) -> Vec<usize> {
        let mut starts: Vec<usize> = self
            .lines
            .iter()
            .filter(|(_, line)| line.entry)
            .map(|(start, _)| *start)
            .collect();
        starts.sort_unstable();
        starts
    }

    /// The end of the block the label that starts at `label` opens: through its `Return` or `End`, or before the next
    /// label or program unit.
    pub(crate) fn label_block_end(&self, label: usize) -> Option<usize> {
        self.label_ends.get(&label).copied()
    }

    /// Records the line that starts with the first token of `node`.
    fn put(&mut self, node: &L4gSyntaxNode, level: usize, printer: usize, entry: bool) {
        if let Some(start) = start_of(node) {
            self.lines.insert(
                start,
                Line {
                    level,
                    printer,
                    entry,
                },
            );
        }
    }

    /// Reads a list written at `depth`, with no label or transaction open. Returns the net change the list makes to
    /// the count of open transactions.
    fn fresh(&mut self, list: &L4gSyntaxNode, depth: usize) -> isize {
        let mut run = Run::new(depth);
        self.list(list, &mut run, depth);
        run.trans
    }

    /// Reads the statements of `list`, which the blocks around it write at `printer`.
    fn list(&mut self, list: &L4gSyntaxNode, run: &mut Run, printer: usize) {
        for statement in list.children() {
            self.statement(&statement, run, printer);
        }
    }

    /// Keeps the end of the label block a statement is part of.
    fn item(&mut self, node: &L4gSyntaxNode, run: &mut Run) {
        let end = usize::from(node.text_trimmed_range().end());
        match node.kind() {
            L4G_LABEL_STATEMENT => {
                if let Some(start) = start_of(node) {
                    self.label_ends.insert(start, end);
                    run.open = Some(start);
                }
            }
            L4G_SUBPROG_STATEMENT => run.open = None,
            L4G_RETURN_STATEMENT | L4G_END_STATEMENT => {
                if let Some(start) = run.open.take() {
                    self.label_ends.insert(start, end);
                }
            }
            _ => {
                if let Some(start) = run.open {
                    self.label_ends.insert(start, end);
                }
            }
        }
    }

    /// Reads one statement of a list: records its line, and its block when it has one, and updates the open label and
    /// transactions of `run`.
    fn statement(&mut self, statement: &L4gSyntaxNode, run: &mut Run, printer: usize) {
        let depth = run.depth;
        match statement.kind() {
            L4G_STATEMENT_SEPARATOR => {}
            L4G_LABEL_STATEMENT => {
                run.label_open = true;
                run.trans = 0;
                self.put(statement, depth, printer, depth == 0);
                self.item(statement, run);
            }
            L4G_LABEL_BLOCK => {
                run.label_open = true;
                run.trans = 0;
                self.put(statement, depth, printer, depth == 0);
                for part in statement.children() {
                    if part.kind() == L4G_STATEMENT_LIST {
                        self.list(&part, run, depth + 1);
                    } else {
                        self.item(&part, run);
                    }
                }
            }
            L4G_TRANSACTION_BLOCK => {
                let used = run.level();
                self.put(statement, used, printer, false);
                run.open_transactions(1);
                let mut closed = false;
                for part in statement.children() {
                    if part.kind() == L4G_STATEMENT_LIST {
                        self.list(&part, run, used + 1);
                        closed = true;
                    } else if closed {
                        // The `Commit` or `Rollback` that closes it: a line of the block, at the level the open
                        // transactions leave it.
                        run.open_transactions(-1);
                        self.put(&part, run.level(), used, false);
                        self.item(&part, run);
                    } else {
                        self.item(&part, run);
                    }
                }
            }
            L4G_SUBPROG_STATEMENT => {
                run.label_open = false;
                run.trans = 0;
                self.put(statement, depth, printer, depth == 0);
                self.item(statement, run);
                self.block(statement, depth);
            }
            L4G_END_STATEMENT => {
                run.label_open = false;
                self.put(statement, depth, printer, false);
                self.item(statement, run);
            }
            L4G_RETURN_STATEMENT => {
                self.put(statement, run.level(), printer, false);
                run.label_open = false;
                run.trans = 0;
                self.item(statement, run);
            }
            L4G_DATABASE_STATEMENT => {
                match statement.first_token().map(|t| t.kind()) {
                    Some(TRBEGIN_KW) => {
                        self.put(statement, run.level(), printer, false);
                        run.open_transactions(1);
                    }
                    Some(COMMIT_KW | ROLLBACK_KW) => {
                        run.open_transactions(-1);
                        self.put(statement, run.level(), printer, false);
                    }
                    _ => self.put(statement, run.level(), printer, false),
                }
                self.item(statement, run);
            }
            L4G_IF_STATEMENT | L4G_CASE_STATEMENT | L4G_FOR_STATEMENT | L4G_WHILE_STATEMENT
            | L4G_REPEAT_STATEMENT => {
                let used = run.level();
                self.put(statement, used, printer, false);
                let delta = self.block(statement, used);
                run.open_transactions(delta);
                self.item(statement, run);
            }
            _ => {
                self.put(statement, run.level(), printer, false);
                self.item(statement, run);
            }
        }
    }

    /// The lines inside the block statement `node`, which is written at `level`: the bodies one level in, and the
    /// clauses and closers that start lines of their own. Returns the net change the block makes to the count of open
    /// transactions of the list around it: its bodies must agree (an `If` that commits in one branch only is
    /// ambiguous), otherwise the block carries no change.
    fn block(&mut self, node: &L4gSyntaxNode, level: usize) -> isize {
        let closer = |kind| {
            node.children_with_tokens()
                .filter_map(|c| c.into_token())
                .find(|t| t.kind() == kind)
        };
        let mut deltas = Vec::new();
        match node.kind() {
            L4G_SUBPROG_STATEMENT => {
                for child in node.children() {
                    match child.kind() {
                        L4G_STATEMENT_LIST => {
                            self.fresh(&child, level + 1);
                        }
                        L4G_END_STATEMENT => self.put(&child, level, level, false),
                        _ => {}
                    }
                }
            }
            L4G_IF_STATEMENT if !is_oneline_if(node) => {
                for child in node.children() {
                    match child.kind() {
                        L4G_STATEMENT_LIST => deltas.push(self.fresh(&child, level + 1)),
                        L4G_ELSIF_CLAUSE_LIST => {
                            for clause in child.children() {
                                deltas.push(self.clause(&clause, level, level + 1));
                            }
                        }
                        L4G_ELSE_CLAUSE => deltas.push(self.clause(&child, level, level + 1)),
                        _ => {}
                    }
                }
                self.closer(closer(ENDIF_KW), level);
            }
            L4G_CASE_STATEMENT => {
                for child in node.children() {
                    match child.kind() {
                        L4G_STATEMENT_LIST => deltas.push(self.fresh(&child, level + 1)),
                        L4G_CASE_CLAUSE_LIST => {
                            for clause in child.children() {
                                deltas.push(self.clause(&clause, level + 1, level + 2));
                            }
                        }
                        _ => {}
                    }
                }
                self.closer(closer(ENDCASE_KW), level);
            }
            L4G_FOR_STATEMENT | L4G_REPEAT_STATEMENT => {
                for child in node.children() {
                    match child.kind() {
                        L4G_STATEMENT_LIST => deltas.push(self.fresh(&child, level + 1)),
                        L4G_NEXT_CLAUSE | L4G_UNTIL_CLAUSE => self.put(&child, level, level, false),
                        _ => {}
                    }
                }
            }
            L4G_WHILE_STATEMENT => {
                for child in node.children() {
                    if child.kind() == L4G_STATEMENT_LIST {
                        deltas.push(self.fresh(&child, level + 1));
                    }
                }
                self.closer(closer(WEND_KW), level);
            }
            _ => {}
        }
        agree(&deltas)
    }

    /// A clause that starts a line at `level`, with a body one level in. Returns the change its body makes to the
    /// count of open transactions.
    fn clause(&mut self, clause: &L4gSyntaxNode, level: usize, body: usize) -> isize {
        self.put(clause, level, level, false);
        let deltas: Vec<isize> = clause
            .children()
            .filter(|child| child.kind() == L4G_STATEMENT_LIST)
            .map(|child| self.fresh(&child, body))
            .collect();
        agree(&deltas)
    }

    /// The token that closes a block, which starts a line at `level`.
    fn closer(&mut self, token: Option<L4gSyntaxToken>, level: usize) {
        if let Some(token) = token {
            self.lines.insert(
                usize::from(token.text_trimmed_range().start()),
                Line {
                    level,
                    printer: level,
                    entry: false,
                },
            );
        }
    }
}

/// The most transactions `Run` counts as open: the parser's nesting limit (`MAX_DEPTH` in `biome_l4g_parser`), which
/// a tree without errors never passes.
const MAX_OPEN_TRANSACTIONS: isize = 200;

/// The open label and transactions while the statements of one list are read in order.
struct Run {
    /// The level the list is written at.
    depth: usize,
    /// A label is open: its body is one level in.
    label_open: bool,
    /// The open transactions: signed, because a `Commit` in a nested list closes one that the outer list opened.
    trans: isize,
    /// The label whose block end is being read, by the start of the label.
    open: Option<usize>,
}

impl Run {
    fn new(depth: usize) -> Self {
        Self {
            depth,
            label_open: false,
            trans: 0,
            open: None,
        }
    }

    /// Opens (`delta > 0`) or closes transactions. The count is clamped to `MAX_OPEN_TRANSACTIONS` either way: past
    /// the parser's nesting limit a `Trbegin` is a bare statement (only an error tree, formatted with
    /// `formatWithErrors`, has one), and an unbounded count would indent every following line one level further, so
    /// a run of them would grow the output with the square of its length.
    fn open_transactions(&mut self, delta: isize) {
        self.trans = (self.trans + delta).clamp(-MAX_OPEN_TRANSACTIONS, MAX_OPEN_TRANSACTIONS);
    }

    /// The level of an ordinary line.
    fn level(&self) -> usize {
        ((self.depth + usize::from(self.label_open)) as isize + self.trans).max(0) as usize
    }
}

/// The source offset where the first token of `node` starts.
fn start_of(node: &L4gSyntaxNode) -> Option<usize> {
    node.first_token()
        .map(|t| usize::from(t.text_trimmed_range().start()))
}

/// The change the bodies of a block make to the open transaction count, when they all make the same one; none when
/// they differ or there is no body.
fn agree(deltas: &[isize]) -> isize {
    match deltas.split_first() {
        Some((first, rest)) if rest.iter().all(|delta| delta == first) => *first,
        _ => 0,
    }
}
