//! The semantic model as an analyzer service, wired the way `biome_css_analyze` wires its own.
//!
//! A visitor runs in the syntax phase and puts the [`SemanticModel`] of the script, and a slot for its statement flow
//! that the first rule to need it fills, in the service bag. Rules then query [`Semantic<N>`] (a syntax node plus the
//! model) or [`SemanticServices`] (the whole model).

use crate::flow::Flow;
use biome_analyze::{
    AddVisitor, FromServices, Phase, Phases, QueryKey, QueryMatch, Queryable, RuleKey,
    RuleMetadata, ServiceBag, ServicesDiagnostic, SyntaxVisitor, Visitor, VisitorContext,
    VisitorStartContext,
};
use biome_l4g_semantic::{SemanticModel, semantic_model};
use biome_l4g_syntax::{L4gLanguage, L4gRoot, L4gSyntaxNode};
use biome_rowan::{AstNode, SyntaxKindSet, TextRange, WalkEvent};
use std::cell::OnceCell;
use std::rc::Rc;

/// The service rules read the model from.
///
/// Using this type as a rule `Query` makes the analyzer inspect the whole document even when it has none of the nodes the
/// rule looks at. Prefer [`Semantic<N>`], which runs the rule only for the nodes of type `N`.
pub struct SemanticServices {
    model: SemanticModel,
    flow: FlowCell,
}

/// The [`Flow`] of the script, built the first time a rule asks for it and shared by every rule.
#[derive(Clone, Default)]
struct FlowCell(Rc<OnceCell<Flow>>);

impl SemanticServices {
    pub fn model(&self) -> &SemanticModel {
        &self.model
    }

    /// The statements of the script in source order, with the model's events hung on them.
    pub(crate) fn flow(&self) -> &Flow {
        self.flow.0.get_or_init(|| Flow::new(&self.model))
    }
}

impl FromServices for SemanticServices {
    fn from_services(
        rule_key: &RuleKey,
        _rule_metadata: &RuleMetadata,
        services: &ServiceBag,
    ) -> Result<Self, ServicesDiagnostic> {
        let model: &SemanticModel = services
            .get_service()
            .ok_or_else(|| ServicesDiagnostic::new(rule_key.rule_name(), &["SemanticModel"]))?;
        let flow: &FlowCell = services
            .get_service()
            .ok_or_else(|| ServicesDiagnostic::new(rule_key.rule_name(), &["Flow"]))?;

        Ok(Self {
            model: model.clone(),
            flow: flow.clone(),
        })
    }
}

impl Phase for SemanticServices {
    fn phase() -> Phases {
        Phases::Semantic
    }
}

/// Queries the whole model, without matching a node.
impl Queryable for SemanticServices {
    type Input = SemanticModelEvent;
    type Output = SemanticModel;

    type Language = L4gLanguage;
    type Services = Self;

    fn build_visitor(analyzer: &mut impl AddVisitor<Self::Language>, _: &L4gRoot) {
        analyzer.add_visitor(Phases::Syntax, || SemanticModelBuilderVisitor);
        analyzer.add_visitor(Phases::Semantic, || SemanticModelVisitor);
    }

    fn unwrap_match(services: &ServiceBag, _: &SemanticModelEvent) -> Self::Output {
        services
            .get_service::<SemanticModel>()
            .expect("SemanticModel service is not registered")
            .clone()
    }
}

/// Builds the model once, before any rule runs.
pub(crate) struct SemanticModelBuilderVisitor;

impl Visitor for SemanticModelBuilderVisitor {
    type Language = L4gLanguage;

    fn start(&mut self, ctx: VisitorStartContext<L4gLanguage>) {
        if ctx.services.get_service::<SemanticModel>().is_some() {
            return;
        }
        ctx.services.insert_service(semantic_model(ctx.root));
        ctx.services.insert_service(FlowCell::default());
    }

    fn visit(&mut self, _: &WalkEvent<L4gSyntaxNode>, _: VisitorContext<L4gLanguage>) {}

    fn visited_kinds(
        &self,
        _: Option<SyntaxKindSet<L4gLanguage>>,
    ) -> Option<SyntaxKindSet<L4gLanguage>> {
        Some(SyntaxKindSet::EMPTY)
    }
}

/// Matches the root once, so a rule that queries [`SemanticServices`] runs once per file.
pub struct SemanticModelVisitor;

pub struct SemanticModelEvent(TextRange);

impl QueryMatch for SemanticModelEvent {
    fn text_range(&self) -> TextRange {
        self.0
    }
}

impl Visitor for SemanticModelVisitor {
    type Language = L4gLanguage;

    fn visit(&mut self, event: &WalkEvent<L4gSyntaxNode>, mut ctx: VisitorContext<Self::Language>) {
        let WalkEvent::Enter(root) = event else {
            return;
        };
        if root.parent().is_some() {
            return;
        }
        ctx.match_query(SemanticModelEvent(root.text_range_with_trivia()));
    }

    fn visited_kinds(
        &self,
        _: Option<SyntaxKindSet<L4gLanguage>>,
    ) -> Option<SyntaxKindSet<L4gLanguage>> {
        Some(L4gRoot::KIND_SET)
    }
}

/// A syntax node of type `N` together with the model, for rules that need names, aliases, units or taint.
///
/// ```ignore
/// impl Rule for SampleRule {
///     type Query = Semantic<L4gDatabaseStatement>;
///     // ...
///     fn run(ctx: &RuleContext<Self>) -> Self::Signals {
///         let node = ctx.query();
///         let model = ctx.model();
///         // ...
///     }
/// }
/// ```
#[derive(Clone)]
pub struct Semantic<N>(pub N);

impl<N> Queryable for Semantic<N>
where
    N: AstNode<Language = L4gLanguage> + 'static,
{
    type Input = L4gSyntaxNode;
    type Output = N;

    type Language = L4gLanguage;
    type Services = SemanticServices;

    fn build_visitor(analyzer: &mut impl AddVisitor<L4gLanguage>, _: &L4gRoot) {
        analyzer.add_visitor(Phases::Syntax, || SemanticModelBuilderVisitor);
        analyzer.add_visitor(Phases::Semantic, SyntaxVisitor::default);
    }

    fn key() -> QueryKey<Self::Language> {
        QueryKey::Syntax(N::KIND_SET)
    }

    fn unwrap_match(_: &ServiceBag, node: &Self::Input) -> Self::Output {
        N::unwrap_cast(node.clone())
    }
}
