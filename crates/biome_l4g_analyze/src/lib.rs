//! The Sage X3 4GL (L4G) linter.
//!
//! The crate follows the layout of the other Biome analyzers: a `registry` of the rule groups, native suppression comments
//! (`# biome-ignore lint/<group>/<rule>: reason`), and a `services` module that gives rules the semantic model of
//! `biome_l4g_semantic`. Rules live under `src/lint/<group>/` and are listed in their group module.

#![deny(clippy::use_self)]

mod flow;
mod lint;
pub mod options;
mod registry;
pub mod services;
mod sql_checks;
mod suppression;
mod suppression_action;
mod utils;

pub use crate::utils::{is_generated, spelling_distance};

pub use crate::registry::visit_registry;
pub use crate::suppression::L4gSuppression;
use crate::suppression_action::L4gSuppressionAction;
pub use crate::suppression_action::{
    inline_suppression_tokens, inline_suppression_tokens_with_newline, single_line_reason,
};
use biome_analyze::{
    AnalysisFilter, AnalyzerOptions, AnalyzerSignal, ControlFlow, LanguageRoot, MatchQueryParams,
    MetadataRegistry, RuleRegistry,
};
use biome_diagnostics::Error;
use biome_l4g_syntax::L4gLanguage;
use std::ops::Deref;
use std::sync::LazyLock;

pub static METADATA: LazyLock<MetadataRegistry> = LazyLock::new(|| {
    let mut metadata = MetadataRegistry::default();
    visit_registry(&mut metadata);
    metadata
});

/// Runs the analyzer on `root`, restricted by `filter`, and calls `emit_signal` for every diagnostic or action.
///
/// A script the platform generates (see [`is_generated`]) is not analysed: nobody edits it, and the platform writes it
/// again from the dictionary.
pub fn analyze<'a, F, B>(
    root: &LanguageRoot<L4gLanguage>,
    filter: AnalysisFilter,
    options: &'a AnalyzerOptions,
    emit_signal: F,
) -> (Option<B>, Vec<Error>)
where
    F: FnMut(&dyn AnalyzerSignal<L4gLanguage>) -> ControlFlow<B> + 'a,
    B: 'a,
{
    analyze_with_inspect_matcher(root, filter, |_| {}, options, emit_signal)
}

/// Like [`analyze`], with a function that sees every query match before the rules do.
pub fn analyze_with_inspect_matcher<'a, V, F, B>(
    root: &LanguageRoot<L4gLanguage>,
    filter: AnalysisFilter,
    inspect_matcher: V,
    options: &'a AnalyzerOptions,
    emit_signal: F,
) -> (Option<B>, Vec<Error>)
where
    V: FnMut(&MatchQueryParams<L4gLanguage>) + 'a,
    F: FnMut(&dyn AnalyzerSignal<L4gLanguage>) -> ControlFlow<B> + 'a,
    B: 'a,
{
    run(
        root,
        filter,
        inspect_matcher,
        options,
        METADATA.deref(),
        |registry| visit_registry(registry),
        emit_signal,
    )
}

fn run<'a, V, F, B>(
    root: &LanguageRoot<L4gLanguage>,
    filter: AnalysisFilter,
    inspect_matcher: V,
    options: &'a AnalyzerOptions,
    metadata: &MetadataRegistry,
    register: impl FnOnce(&mut biome_analyze::RuleRegistryBuilder<'_, L4gLanguage>),
    mut emit_signal: F,
) -> (Option<B>, Vec<Error>)
where
    V: FnMut(&MatchQueryParams<L4gLanguage>) + 'a,
    F: FnMut(&dyn AnalyzerSignal<L4gLanguage>) -> ControlFlow<B> + 'a,
    B: 'a,
{
    if is_generated(&options.file_path, root) {
        return (None, Vec::new());
    }
    let mut registry = RuleRegistry::builder(&filter, root);
    register(&mut registry);

    let (registry, services, diagnostics, visitors) = registry.build();

    // Bail if we can't parse a rule option
    if !diagnostics.is_empty() {
        return (None, diagnostics);
    }

    let mut analyzer = biome_analyze::Analyzer::new(
        metadata,
        biome_analyze::InspectMatcher::new(registry, inspect_matcher),
        Box::new(L4gSuppression),
        Box::new(L4gSuppressionAction),
        &mut emit_signal,
    );

    for ((phase, _), visitor) in visitors {
        analyzer.add_visitor(phase, visitor);
    }

    let ctx = biome_analyze::AnalyzerContext {
        root: root.clone(),
        range: filter.range,
        services,
        options,
    };
    let result = analyzer.run(ctx);

    (result, diagnostics)
}

#[cfg(test)]
mod tests;
