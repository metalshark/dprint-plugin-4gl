//! Entry units: how a script splits into a main body, labels and program units, and the names each unit declares.

use biome_l4g_syntax::syntax_ext::normalize_name;
use biome_l4g_syntax::{
    AnyL4gExpression, AnyL4gStatement, L4gDeclarationStatement, L4gDeclaratorList, L4gForColumn,
    L4gLabelBlock, L4gMaskDeclarator, L4gRoot, L4gSubprogStatement, L4gSyntaxKind, L4gSyntaxNode,
    L4gSyntaxToken, L4gType, L4gTypedDeclarationStatement,
};
use biome_rowan::{AstNode, AstNodeList, AstSeparatedList, TextRange};
use biome_string_case::StrLikeExtension;

/// The kinds of entry unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gUnitKind {
    /// The statements outside every label and program unit.
    Main,
    /// A label block: `$LABEL` up to and including the `Return` that closes it, or the `End` right after it.
    Label,
    Subprog,
    Funprog,
    Fmethod,
    Method,
}

impl L4gUnitKind {
    /// `true` for the four program units that have a header and their own parameters.
    pub fn is_program(self) -> bool {
        matches!(
            self,
            Self::Subprog | Self::Funprog | Self::Fmethod | Self::Method
        )
    }

    fn of_program(program: &L4gSubprogStatement) -> Self {
        match program.keyword().map(|t| t.kind()) {
            Ok(L4gSyntaxKind::FUNPROG_KW) => Self::Funprog,
            Ok(L4gSyntaxKind::FMETHOD_KW) => Self::Fmethod,
            Ok(L4gSyntaxKind::METHOD_KW) => Self::Method,
            _ => Self::Subprog,
        }
    }
}

/// An entry unit: a piece of a script that can be entered from outside.
#[derive(Debug, Clone)]
pub struct L4gUnit {
    pub kind: L4gUnitKind,
    /// The label or program name, upper case. `None` for the main body.
    pub name: Option<String>,
    /// The range of the name.
    pub name_range: Option<TextRange>,
    /// The program statement for the four program kinds.
    pub header: Option<L4gSubprogStatement>,
    /// For a label inside the body of a program unit, the index of that unit in [`crate::SemanticModel::units`].
    pub parent: Option<usize>,
    /// The statements that belong to the unit: those at the list level of the script, or the body of a program unit
    /// without its labels. A label unit starts with its label statement. A program unit's closing `End` is not in the
    /// list; see [`L4gUnit::roots`].
    pub statements: Vec<AnyL4gStatement>,
}

impl L4gUnit {
    fn new(kind: L4gUnitKind) -> Self {
        Self {
            kind,
            name: None,
            name_range: None,
            header: None,
            parent: None,
            statements: Vec::new(),
        }
    }

    /// The program unit whose scope this unit shares: its parent for a label inside a program unit, itself otherwise.
    pub fn owner(&self, index: usize) -> usize {
        self.parent.unwrap_or(index)
    }

    /// The syntax nodes that make up the unit: its statements, and for a program unit the closing `End` with its value.
    /// Labels inside a program unit are separate units and are not under these nodes.
    pub fn roots(&self) -> Vec<L4gSyntaxNode> {
        let mut roots: Vec<L4gSyntaxNode> =
            self.statements.iter().map(|s| s.syntax().clone()).collect();
        if let Some(end) = self.header.as_ref().and_then(L4gSubprogStatement::end) {
            roots.push(end.syntax().clone());
        }
        roots
    }

    /// `true` when the unit has no statement besides separators (and, for a program unit, no header).
    pub fn is_empty(&self) -> bool {
        self.header.is_none()
            && self
                .statements
                .iter()
                .all(|s| matches!(s, AnyL4gStatement::L4gStatementSeparator(_)))
    }

    /// The parameters of a program unit.
    pub fn parameter_names(&self) -> Vec<(String, TextRange)> {
        self.header
            .as_ref()
            .map_or_default(L4gSubprogStatement::parameter_names)
    }

    /// The names the unit declares: its parameters, its `Local`, `Global`, `Const`, `Variable`, `Value` and `Extern`
    /// lines and its declarations with no scope word, `For` columns and masks.
    pub(crate) fn declared_names(&self) -> Vec<L4gDeclaredName> {
        let mut out: Vec<L4gDeclaredName> = self
            .parameter_names()
            .into_iter()
            .map(|(name, range)| L4gDeclaredName {
                name,
                range,
                kind: L4gDeclKind::Parameter,
                ty: None,
                dimensions: 0,
            })
            .collect();
        for node in self.roots().iter().flat_map(L4gSyntaxNode::descendants) {
            collect_declared(&node, &mut out);
        }
        out
    }
}

/// What introduced a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gDeclKind {
    /// A parameter of a `Subprog`, `Funprog`, `Fmethod` or `Method`.
    Parameter,
    /// `Local`, and a declaration with no scope word (`Integer N`).
    Local,
    Global,
    Const,
    Variable,
    /// `Value`: an argument passed by value, declared on a line of the body.
    Value,
    Extern,
    /// A column of `For (Char X) From ... Sql`.
    ForColumn,
    /// A mask name.
    Mask,
}

/// A name introduced in a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L4gDeclaredName {
    /// Upper case, without `$`.
    pub name: String,
    pub range: TextRange,
    pub kind: L4gDeclKind,
    /// The type word, lower case, when the declaration has one.
    pub ty: Option<String>,
    /// The number of dimension groups: `A(2)(3)` is 2 for a `Local Integer`; the length of a `Char` is not a dimension.
    pub dimensions: usize,
}

fn token_name(token: &L4gSyntaxToken) -> String {
    normalize_name(token.text_trimmed())
}

fn type_text(ty: &L4gType) -> Option<String> {
    Some(
        ty.value_token()
            .ok()?
            .text_trimmed()
            .to_ascii_lowercase_cow()
            .into_owned(),
    )
}

fn decl_kind(statement: &L4gDeclarationStatement) -> L4gDeclKind {
    match statement.scope().map(|t| t.kind()) {
        Ok(L4gSyntaxKind::GLOBAL_KW) => L4gDeclKind::Global,
        Ok(L4gSyntaxKind::CONST_KW) => L4gDeclKind::Const,
        Ok(L4gSyntaxKind::VARIABLE_KW) => L4gDeclKind::Variable,
        Ok(L4gSyntaxKind::VALUE_KW) => L4gDeclKind::Value,
        Ok(L4gSyntaxKind::EXTERN_KW) => L4gDeclKind::Extern,
        _ => L4gDeclKind::Local,
    }
}

/// The names of a declarator list, all of one kind and type.
fn declarator_names(
    declarators: L4gDeclaratorList,
    kind: L4gDeclKind,
    ty: Option<String>,
    out: &mut Vec<L4gDeclaredName>,
) {
    for declarator in declarators.iter().flatten() {
        if let Some(declarator) = declarator.as_l4g_declarator()
            && let Some(token) = declarator.name().ok().and_then(|n| n.value_token().ok())
        {
            out.push(L4gDeclaredName {
                name: token_name(&token),
                range: token.text_trimmed_range(),
                kind,
                ty: ty.clone(),
                dimensions: declarator.dimensions().len(),
            });
        }
    }
}

fn collect_declared(node: &L4gSyntaxNode, out: &mut Vec<L4gDeclaredName>) {
    if let Some(d) = L4gDeclarationStatement::cast_ref(node) {
        let ty = d.ty().as_ref().and_then(type_text);
        declarator_names(d.declarators(), decl_kind(&d), ty, out);
    } else if let Some(d) = L4gTypedDeclarationStatement::cast_ref(node) {
        let ty = d.ty().ok().as_ref().and_then(type_text);
        declarator_names(d.declarators(), L4gDeclKind::Local, ty, out);
    } else if let Some(c) = L4gForColumn::cast_ref(node) {
        if let Ok(declarator) = c.declarator()
            && let Some(token) = declarator.name().ok().and_then(|n| n.value_token().ok())
        {
            out.push(L4gDeclaredName {
                name: token_name(&token),
                range: token.text_trimmed_range(),
                kind: L4gDeclKind::ForColumn,
                ty: c.ty().ok().as_ref().and_then(type_text),
                dimensions: declarator.dimensions().len(),
            });
        }
    } else if let Some(m) = L4gMaskDeclarator::cast_ref(node)
        && let Some(AnyL4gExpression::L4gNameReference(n)) = m.name()
        && let Ok(token) = n.value_token()
    {
        out.push(L4gDeclaredName {
            name: token_name(&token),
            range: token.text_trimmed_range(),
            kind: L4gDeclKind::Mask,
            ty: None,
            dimensions: 0,
        });
    }
}

/// The entry units of a script, in source order, with the main body first (it exists even when empty).
///
/// A script has up to three layouts: a main body that ends at a root-level `End`, then labels, then program units; or
/// a program unit only. Each label block is a unit; an `End` right after a block that no `Return` closes ends it too.
/// Label blocks at the top level of a program unit's body are label units too, with that unit as their
/// [`L4gUnit::parent`]; the program unit keeps the rest of its body. Statements outside every unit belong to the main
/// body.
pub(crate) fn entry_units(root: &L4gRoot) -> Vec<L4gUnit> {
    let mut units = vec![L4gUnit::new(L4gUnitKind::Main)];
    let stay = split_list(root.statements(), None, &mut units);
    units[0].statements = stay;
    units
}

/// Splits one statement list into the statements that stay with the owner and the label units that start in it. Label
/// units and, at the top level, program units are appended to `units`.
fn split_list(
    statements: impl IntoIterator<Item = AnyL4gStatement>,
    parent: Option<usize>,
    units: &mut Vec<L4gUnit>,
) -> Vec<AnyL4gStatement> {
    let mut stay = Vec::new();
    // The label unit that an `End` written right after it closes.
    let mut open: Option<usize> = None;
    for statement in statements {
        match &statement {
            AnyL4gStatement::L4gSubprogStatement(program) if parent.is_none() => {
                open = None;
                let index = units.len();
                let mut unit = L4gUnit::new(L4gUnitKind::of_program(program));
                let name = program.name().ok().and_then(|n| n.value_token().ok());
                unit.name = name.as_ref().map(token_name);
                unit.name_range = name.as_ref().map(L4gSyntaxToken::text_trimmed_range);
                unit.header = Some(program.clone());
                units.push(unit);
                units[index].statements = split_list(program.body(), Some(index), units);
            }
            AnyL4gStatement::L4gLabelBlock(block) => {
                let (unit, closed) = label_unit(block, parent);
                open = (!closed).then_some(units.len());
                units.push(unit);
            }
            AnyL4gStatement::L4gEndStatement(_) if open.is_some() => {
                if let Some(index) = open.take() {
                    units[index].statements.push(statement);
                }
            }
            AnyL4gStatement::L4gStatementSeparator(_) => stay.push(statement),
            _ => {
                open = None;
                stay.push(statement);
            }
        }
    }
    stay
}

/// The unit of a label block, and whether a `Return` closes it.
fn label_unit(block: &L4gLabelBlock, parent: Option<usize>) -> (L4gUnit, bool) {
    let mut unit = L4gUnit::new(L4gUnitKind::Label);
    unit.parent = parent;
    if let Ok(label) = block.label() {
        let token = label.label().ok().and_then(|l| l.value_token().ok());
        unit.name = token.as_ref().map(token_name);
        unit.name_range = token.as_ref().map(L4gSyntaxToken::text_trimmed_range);
        unit.statements
            .push(AnyL4gStatement::L4gLabelStatement(label));
    }
    unit.statements.extend(block.body());
    let closed = unit
        .statements
        .iter()
        .rfind(|s| !matches!(s, AnyL4gStatement::L4gStatementSeparator(_)))
        .is_some_and(|s| matches!(s, AnyL4gStatement::L4gReturnStatement(_)));
    (unit, closed)
}
