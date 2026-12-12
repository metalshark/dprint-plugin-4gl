//! Alignment, a two-pass table rule. The planner reads the column widths of each run of consecutive declarations of
//! one class and depth (the first pass), then pads each cell to them (the second pass) by setting the blank before
//! the first token of each cell.

use crate::continuation::display_width;
use crate::line::{Before, WrittenLine};

/// Aligns the lines of one run. A line without `cells` (a declaration that wraps) is left as it is.
pub(crate) fn align_run(run: &mut [(usize, Vec<WrittenLine>)]) {
    // First pass: the width of each column, over the cells that are not last and not empty.
    let mut widths: Vec<usize> = Vec::new();
    for line in run.iter().flat_map(|(_, lines)| lines) {
        if let Some(c) = &line.cells {
            for (k, col) in c.cols.iter().enumerate() {
                if k + 1 < c.cols.len() && !col.is_empty() {
                    if widths.len() <= k {
                        widths.resize(k + 1, 0);
                    }
                    widths[k] = widths[k].max(display_width(col));
                }
            }
        }
    }
    // Second pass: the blanks that pad each cell to its column. An empty cell keeps its column width when another
    // row fills the column, so names line up.
    for line in run.iter_mut().flat_map(|(_, lines)| lines) {
        let WrittenLine { layouts, cells } = line;
        let Some(c) = cells.as_ref() else {
            continue;
        };
        let n = c.cols.len();
        let width = |k: usize| widths.get(k).copied().unwrap_or(0);
        let mut gap = 0usize;
        let mut seen = false;
        for (k, col) in c.cols.iter().enumerate() {
            if col.is_empty() {
                if k + 1 < n && width(k) > 0 {
                    gap += width(k) + 1;
                }
                continue;
            }
            if seen && let Some(layout) = layouts.get_mut(c.starts[k]) {
                layout.before = Before::Pad(gap);
            }
            let pad = if k + 1 < n {
                width(k).saturating_sub(display_width(col))
            } else {
                0
            };
            gap = pad + 1;
            seen = true;
        }
    }
}
