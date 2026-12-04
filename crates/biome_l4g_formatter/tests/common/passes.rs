//! The option passes shared by the option matrix and the corpus snapshot.

use biome_l4g_formatter::{FunctionCase, IndentStyle, KeywordCase, L4gFormatOptions, LineWidth};

/// Four case passes, then align off, split, tab and blank lines 0, each at three line widths.
pub fn option_passes() -> Vec<(String, L4gFormatOptions)> {
    let width = |w: u16| LineWidth::try_from(w).expect("line width");
    let mut passes = Vec::new();
    for (i, (keyword_case, function_case)) in [
        (KeywordCase::Title, FunctionCase::Lower),
        (KeywordCase::Upper, FunctionCase::Upper),
        (KeywordCase::Lower, FunctionCase::Keep),
        (KeywordCase::Keep, FunctionCase::Lower),
    ]
    .into_iter()
    .enumerate()
    {
        for w in [120u16, 60, 40] {
            let options = L4gFormatOptions {
                keyword_case,
                function_case,
                line_width: width(w),
                ..L4gFormatOptions::default()
            };
            passes.push((format!("case{i}-w{w}"), options));
        }
    }
    for w in [120u16, 60, 40] {
        for name in ["noalign", "split", "tab", "blank0"] {
            let mut options = L4gFormatOptions {
                line_width: width(w),
                ..L4gFormatOptions::default()
            };
            match name {
                "noalign" => options.align_declarations = false,
                "split" => options.split_declarations = true,
                "tab" => options.indent_style = IndentStyle::Tab,
                _ => options.max_blank_lines = 0,
            }
            passes.push((format!("{name}-w{w}"), options));
        }
    }
    passes
}
