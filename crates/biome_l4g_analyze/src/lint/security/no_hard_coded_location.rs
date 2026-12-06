use crate::options::NoHardCodedLocationOptions;
use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gStringLiteralExpression;
use biome_rowan::{AstNode, TextRange};
use regex::Regex;
use std::sync::LazyLock;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+\.[\w.]+").unwrap());
static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)https?://").unwrap());
static HOST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\blocalhost\b|\b\d{1,3}(?:\.\d{1,3}){3}\b").unwrap());
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z]:\\|\\\\").unwrap());

declare_lint_rule! {
    /// Disallow host names, URLs, folders, e-mail addresses and paths written as string literals.
    ///
    /// A literal host, URL, folder, mailbox or path ties the script to one environment and can leak contact details.
    /// Read the value from a parameter or a table instead.
    ///
    /// The rule reports e-mail addresses, URLs, `localhost` and IPv4 addresses, and Windows drive or network paths.
    /// It also reports the folder names listed in the `folderNames` option, which is empty by default.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Local Char TARGET(100)
    /// TARGET = "https://service.example.invalid/api"
    /// ```
    ///
    /// ```src,expect_diagnostic
    /// Local Char TARGET(100)
    /// TARGET = "C:\exports\out.txt"
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Local Char TARGET(100)
    /// TARGET = filpath("TMP", "out", "txt", 0)
    /// ```
    ///
    /// ## Options
    ///
    /// ### `folderNames`
    ///
    /// Folder names that must not be written as literals. A name matches as a whole word, without regard to case.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "folderNames": ["SEEDLIVE"]
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Local Char FOLDER(20)
    /// FOLDER = "SEEDLIVE"
    /// ```
    ///
    pub NoHardCodedLocation {
        version: "next",
        name: "noHardCodedLocation",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

/// A kind of location, and the range of the literal that holds it.
pub struct Location {
    kind: &'static str,
    range: TextRange,
}

impl Rule for NoHardCodedLocation {
    type Query = Ast<L4gStringLiteralExpression>;
    type State = Location;
    type Signals = Vec<Self::State>;
    type Options = NoHardCodedLocationOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let literal = ctx.query();
        let Some(value) = literal.value() else {
            return Vec::new();
        };
        let range = literal.syntax().text_trimmed_range();
        let mut found = Vec::new();
        let mut check = |matches: bool, kind: &'static str| {
            if matches {
                found.push(Location { kind, range });
            }
        };
        check(EMAIL.is_match(&value), "e-mail address");
        check(URL.is_match(&value), "URL");
        check(HOST.is_match(&value), "host name or IP address");
        check(PATH.is_match(&value), "file path");
        check(
            ctx.options()
                .folder_names
                .iter()
                .any(|name| contains_word(&value, name)),
            "folder name",
        );
        found
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    "This literal holds a hard-coded "{state.kind}"."
                },
            )
            .note(markup! {
                "A literal location ties the script to one environment and can leak contact details."
            })
            .note(markup! {
                "Read the value from a parameter or a table."
            }),
        )
    }
}

/// `true` when `word` occurs in `text` as a whole word, without regard to case.
fn contains_word(text: &str, word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut lower_text = text.to_string();
    lower_text.make_ascii_lowercase();
    let mut lower_word = word.to_string();
    lower_word.make_ascii_lowercase();
    lower_text.match_indices(&lower_word).any(|(start, found)| {
        let before = lower_text[..start].chars().next_back();
        let after = lower_text[start + found.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}
