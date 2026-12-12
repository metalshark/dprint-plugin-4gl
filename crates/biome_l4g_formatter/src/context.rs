//! The format context (the comments, the facts and plans of the script, and the progress of the run) and the options
//! of the formatter.

use crate::L4gCommentStyle;
use crate::comments::{FormatL4gLeadingComment, L4gComments};
use crate::emit::EmitState;
use crate::facts::Facts;
use crate::plans::Plans;
use biome_formatter::rowan::RowanSource;
use biome_formatter::rowan::prelude::PrinterOptions;
use biome_formatter::{
    CstFormatContext, FormatContext, FormatOptions, IndentStyle, IndentWidth, LineEnding,
    LineWidth, TrailingNewline, TransformSourceMap,
};
use biome_l4g_syntax::L4gLanguage;
use std::fmt;
use std::rc::Rc;

#[derive(Debug)]
pub struct L4gFormatContext {
    options: L4gFormatOptions,
    comments: Rc<L4gComments>,
    facts: Rc<Facts>,
    plans: Rc<Plans>,
    state: EmitState,
}

impl L4gFormatContext {
    pub(crate) fn new(
        options: L4gFormatOptions,
        comments: L4gComments,
        facts: Facts,
        plans: Plans,
    ) -> Self {
        Self {
            options,
            comments: Rc::new(comments),
            state: EmitState::default(),
            facts: Rc::new(facts),
            plans: Rc::new(plans),
        }
    }

    pub(crate) fn facts(&self) -> &Facts {
        &self.facts
    }

    /// Keep source slices alive while the formatter mutates its output buffer.
    pub(crate) fn shared_facts(&self) -> Rc<Facts> {
        Rc::clone(&self.facts)
    }

    /// The layout of every line, which a rule reads while it writes (see `plans`).
    pub(crate) fn plans(&self) -> Rc<Plans> {
        Rc::clone(&self.plans)
    }

    pub(crate) fn state(&self) -> &EmitState {
        &self.state
    }

    pub(crate) fn state_mut(&mut self) -> &mut EmitState {
        &mut self.state
    }
}

impl FormatContext for L4gFormatContext {
    type Options = L4gFormatOptions;
    type Source = RowanSource;

    fn options(&self) -> &Self::Options {
        &self.options
    }

    /// The source is never transformed before formatting, so there is no source map.
    fn source_map(&self) -> Option<&TransformSourceMap> {
        None
    }
}

impl CstFormatContext for L4gFormatContext {
    type Language = L4gLanguage;
    type Style = L4gCommentStyle;
    type CommentRule = FormatL4gLeadingComment;

    fn comments(&self) -> &L4gComments {
        &self.comments
    }
}

/// Declares a string-valued option: the enum (its first variant is the default), the names the
/// configuration uses for each variant, the parser for those names and `Display`. A host reads its configuration
/// through `FromStr`, writes it back with `as_str` and lists the choices from `NAMES`, so a variant is added in
/// one place. The type is serde-free: a host that serialises it does so through `as_str`.
macro_rules! option_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $( $(#[$vmeta:meta])* $variant:ident = $text:literal ),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $( $(#[$vmeta])* $variant ),+
        }

        impl $name {
            /// The configuration names of every variant, in declaration order.
            pub const NAMES: &'static [&'static str] = &[$($text),+];

            /// The configuration name of this variant.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $text ),+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl std::str::FromStr for $name {
            type Err = String;

            fn from_str(text: &str) -> Result<Self, String> {
                match text {
                    $( $text => Ok(Self::$variant), )+
                    _ => Err(format!("expected one of {}", Self::NAMES.join(", "))),
                }
            }
        }
    };
}

option_enum! {
    KeywordCase { #[default] Title = "title", Upper = "upper", Lower = "lower", Keep = "keep" }
}

option_enum! {
    FunctionCase { #[default] Lower = "lower", Upper = "upper", Keep = "keep" }
}

option_enum! {
    IdentifierCase {
        /// Names keep their written case.
        #[default]
        Keep = "keep",
        /// A name is written as it was declared. Undeclared names keep their written case.
        Declaration = "declaration",
    }
}

option_enum! {
    ClassCase {
        /// Class and alias prefixes keep their written case.
        #[default]
        Keep = "keep",
        Upper = "upper",
    }
}

/// The comments that switch formatting off, which follow the convention of the tool that hosts the formatter.
///
/// A comment must start its line, and the directive follows the `#`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum L4gIgnoreComments {
    /// Biome: `# biome-ignore format: reason` keeps the statement below, `# biome-ignore-start format: reason`
    /// and `# biome-ignore-end format: reason` keep a region. As in Biome's suppression comments, the reason is
    /// required, and a comment without one is an ordinary comment.
    #[default]
    Biome,
    /// Three words that a dprint host configures: `# <node>` keeps the statement below, and `# <start>` and
    /// `# <end>` keep a region. The matcher compares the first word of a comment (letters, digits, `_` and `-`)
    /// with each word, so the host that builds this with [`L4gIgnoreComments::dprint_with`] must give three
    /// different words of that kind; the formatter does not check them.
    Dprint {
        node: String,
        start: String,
        end: String,
    },
}

/// The default dprint words.
const DPRINT_NODE: &str = "dprint-ignore";
const DPRINT_START: &str = "dprint-ignore-start";
const DPRINT_END: &str = "dprint-ignore-end";

impl L4gIgnoreComments {
    /// The default dprint words, `dprint-ignore`, `dprint-ignore-start` and `dprint-ignore-end`.
    pub fn dprint() -> Self {
        Self::Dprint {
            node: DPRINT_NODE.to_string(),
            start: DPRINT_START.to_string(),
            end: DPRINT_END.to_string(),
        }
    }

    /// The dprint style with the given words, which the caller has checked (see [`L4gIgnoreComments::Dprint`]).
    pub fn dprint_with(node: String, start: String, end: String) -> Self {
        Self::Dprint { node, start, end }
    }

    /// The words of the dprint style, in the order node, start, end. `None` for Biome's style.
    pub fn dprint_words(&self) -> Option<[&str; 3]> {
        match self {
            Self::Biome => None,
            Self::Dprint { node, start, end } => Some([node, start, end]),
        }
    }
}

/// The options of the 4GL formatter. Each option type owns its names and default.
///
/// The line ending and the trailing newline are Biome's own types, already settled: a host that detects the line
/// ending from the file (dprint's `newLineKind: auto`) or keeps the file's final newline (`eofNewLine: maintain`)
/// reads the text and sets the concrete value. Biome's `LineEnding::Auto` is the platform's line ending, not the
/// file's.
#[derive(Debug, Clone, PartialEq)]
pub struct L4gFormatOptions {
    pub indent_style: IndentStyle,
    pub indent_width: IndentWidth,
    pub line_width: LineWidth,
    pub line_ending: LineEnding,
    pub keyword_case: KeywordCase,
    pub function_case: FunctionCase,
    pub identifier_case: IdentifierCase,
    pub class_case: ClassCase,
    pub align_declarations: bool,
    pub split_declarations: bool,
    /// Whether the output ends with a line ending.
    pub trailing_newline: TrailingNewline,
    /// The largest run of blank lines kept. 0 removes every blank line the formatter does not need (the blank
    /// lines it adds itself, before entries and between declaration groups, stay).
    pub max_blank_lines: usize,
    /// The comments that keep source as written. Biome's by default; a dprint host sets its own.
    pub ignore_comments: L4gIgnoreComments,
}

impl L4gFormatOptions {
    /// The default line width, in columns. Biome's own default is 80.
    const DEFAULT_LINE_WIDTH: u16 = 120;
}

impl Default for L4gFormatOptions {
    fn default() -> Self {
        Self {
            indent_style: IndentStyle::Space,
            indent_width: IndentWidth::default(),
            // `DEFAULT_LINE_WIDTH` is inside the valid range, which a test pins.
            line_width: LineWidth::try_from(Self::DEFAULT_LINE_WIDTH).unwrap_or_default(),
            line_ending: LineEnding::Lf,
            keyword_case: KeywordCase::Title,
            function_case: FunctionCase::Lower,
            identifier_case: IdentifierCase::Keep,
            class_case: ClassCase::Keep,
            align_declarations: true,
            split_declarations: false,
            trailing_newline: TrailingNewline::default(),
            max_blank_lines: 1,
            ignore_comments: L4gIgnoreComments::default(),
        }
    }
}

impl L4gFormatOptions {
    /// The display columns of `depth` indent levels (a tab is as wide as the indent width).
    pub fn indent_columns(&self, depth: usize) -> usize {
        depth * usize::from(self.indent_width.value())
    }

    /// The line width in columns.
    pub fn width(&self) -> usize {
        usize::from(self.line_width.value())
    }
}

impl FormatOptions for L4gFormatOptions {
    fn indent_style(&self) -> IndentStyle {
        self.indent_style
    }

    fn indent_width(&self) -> IndentWidth {
        self.indent_width
    }

    fn line_width(&self) -> LineWidth {
        self.line_width
    }

    fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    fn trailing_newline(&self) -> TrailingNewline {
        self.trailing_newline
    }

    fn as_print_options(&self) -> PrinterOptions {
        PrinterOptions::from(self)
    }
}

impl fmt::Display for L4gFormatOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Indent style: {}", self.indent_style)?;
        writeln!(f, "Indent width: {}", self.indent_width.value())?;
        writeln!(f, "Line ending: {}", self.line_ending)?;
        writeln!(f, "Line width: {}", self.line_width.value())?;
        writeln!(f, "Keyword case: {:?}", self.keyword_case)?;
        writeln!(f, "Function case: {:?}", self.function_case)?;
        writeln!(f, "Identifier case: {:?}", self.identifier_case)?;
        writeln!(f, "Class case: {:?}", self.class_case)?;
        writeln!(f, "Align declarations: {}", self.align_declarations)?;
        writeln!(f, "Split declarations: {}", self.split_declarations)?;
        writeln!(f, "Max blank lines: {}", self.max_blank_lines)?;
        writeln!(f, "Trailing newline: {}", self.trailing_newline)
    }
}

#[cfg(test)]
mod tests {
    use super::{L4gFormatOptions, L4gIgnoreComments};
    use biome_formatter::LineEnding;

    #[test]
    fn option_names_round_trip() {
        use super::KeywordCase;
        for name in KeywordCase::NAMES {
            let case: KeywordCase = name.parse().unwrap();
            assert_eq!(case.as_str(), *name);
            assert_eq!(case.to_string(), *name);
        }
        assert!("sometimes".parse::<KeywordCase>().is_err());
    }

    #[test]
    fn the_defaults_are_the_documented_ones() {
        let options = L4gFormatOptions::default();
        assert_eq!(options.line_width.value(), 120);
        assert_eq!(options.indent_width.value(), 2);
        assert_eq!(options.line_ending, LineEnding::Lf);
        assert!(options.trailing_newline.value());
        assert_eq!(
            options.line_width.value(),
            L4gFormatOptions::DEFAULT_LINE_WIDTH
        );
    }

    #[test]
    fn the_dprint_words_are_read_back() {
        assert_eq!(
            L4gIgnoreComments::dprint().dprint_words(),
            Some(["dprint-ignore", "dprint-ignore-start", "dprint-ignore-end"])
        );
        assert_eq!(L4gIgnoreComments::Biome.dprint_words(), None);
    }
}
