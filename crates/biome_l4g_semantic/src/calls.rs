//! Calls and jumps, and the unit each local one reaches.

use crate::semantic_model::Visibility;
use crate::units::{L4gUnit, L4gUnitKind};
use biome_l4g_syntax::syntax_ext::normalize_name;
use biome_l4g_syntax::{
    AnyL4gExpression, L4gCallStatement, L4gFromClause, L4gFuncExpression, L4gGosubStatement,
    L4gGotoStatement, L4gOnErrorStatement, L4gSyntaxKind, L4gSyntaxNode,
};
use biome_rowan::{AstNode, TextRange};
use rustc_hash::FxHashMap;

/// Where a call goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum L4gCallScript {
    /// No `From` clause: the same script.
    Local,
    /// `From SCRIPT` or `From "SCRIPT"`.
    Named(String),
    /// `From =EXPRESSION`, or an expression that is not a plain name.
    Dynamic,
}

/// The jump or call forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gCalleeKind {
    Gosub,
    Goto,
    Onerrgo,
    Onintgo,
    Call,
    /// `func NAME(...)` and `fmet NAME(...)`.
    Func,
}

impl L4gCalleeKind {
    /// `true` for `Gosub`, `Goto`, `Onerrgo` and `Onintgo`, which reach a label.
    pub fn is_jump(self) -> bool {
        matches!(
            self,
            Self::Gosub | Self::Goto | Self::Onerrgo | Self::Onintgo
        )
    }
}

/// A call, jump or handler found in a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L4gCallee {
    pub kind: L4gCalleeKind,
    /// The label, subprogram or function, upper case. For a `func SCRIPT.NAME` it is the last part.
    pub name: String,
    pub script: L4gCallScript,
    pub range: TextRange,
}

fn script_of(from: Option<L4gFromClause>) -> L4gCallScript {
    let Some(from) = from else {
        return L4gCallScript::Local;
    };
    if from.eq_token().is_some() {
        return L4gCallScript::Dynamic;
    }
    let name = match from.value() {
        Ok(AnyL4gExpression::L4gNameReference(n)) => n
            .value_token()
            .ok()
            .map(|t| normalize_name(t.text_trimmed())),
        Ok(AnyL4gExpression::L4gStringLiteralExpression(s)) => {
            s.value().map(|v| normalize_name(&v))
        }
        _ => None,
    };
    name.map_or(L4gCallScript::Dynamic, L4gCallScript::Named)
}

/// The call or jump a node is, if it is a `Gosub`, `Goto`, `Onerrgo`, `Onintgo` or `Call` statement or a `func`
/// expression. A call whose target is an expression (`Call =X`) has no name and is not a callee.
pub(crate) fn callee_of(node: &L4gSyntaxNode) -> Option<L4gCallee> {
    let (kind, name, script) = if let Some(s) = L4gGosubStatement::cast_ref(node) {
        (
            L4gCalleeKind::Gosub,
            s.label().ok()?.name_text()?,
            script_of(s.from()),
        )
    } else if let Some(s) = L4gGotoStatement::cast_ref(node) {
        (
            L4gCalleeKind::Goto,
            s.label().ok()?.name_text()?,
            script_of(s.from()),
        )
    } else if let Some(s) = L4gOnErrorStatement::cast_ref(node) {
        let kind = if s
            .keyword()
            .is_ok_and(|k| k.kind() == L4gSyntaxKind::ONINTGO_KW)
        {
            L4gCalleeKind::Onintgo
        } else {
            L4gCalleeKind::Onerrgo
        };
        (kind, s.target()?.name_text()?, script_of(s.from()))
    } else if let Some(s) = L4gCallStatement::cast_ref(node) {
        (L4gCalleeKind::Call, s.name_text()?, script_of(s.from()))
    } else {
        let (script, name) = L4gFuncExpression::cast_ref(node)?.script_and_name()?;
        (
            L4gCalleeKind::Func,
            name,
            script.map_or(L4gCallScript::Local, L4gCallScript::Named),
        )
    };
    Some(L4gCallee {
        kind,
        name,
        script,
        range: node.text_trimmed_range(),
    })
}

/// The units of a script by the name a call or jump uses, built once so that each lookup is a hash lookup.
#[derive(Debug, Default)]
pub(crate) struct UnitIndex {
    /// The first label of each name under each owner (`None` for a label outside every program unit).
    labels: FxHashMap<(Option<usize>, String), usize>,
    /// The first `Subprog` of each name.
    subprogs: FxHashMap<String, usize>,
    /// The first `Funprog` or `Fmethod` of each name.
    functions: FxHashMap<String, usize>,
}

impl UnitIndex {
    pub(crate) fn new(units: &[L4gUnit]) -> Self {
        let mut index = Self::default();
        for (position, unit) in units.iter().enumerate() {
            let Some(name) = &unit.name else {
                continue;
            };
            let map = match unit.kind {
                L4gUnitKind::Label => {
                    index
                        .labels
                        .entry((unit.parent, name.clone()))
                        .or_insert(position);
                    continue;
                }
                L4gUnitKind::Subprog => &mut index.subprogs,
                L4gUnitKind::Funprog | L4gUnitKind::Fmethod => &mut index.functions,
                L4gUnitKind::Main | L4gUnitKind::Method => continue,
            };
            map.entry(name.clone()).or_insert(position);
        }
        index
    }

    /// The unit a local call or jump made from unit `caller` reaches.
    ///
    /// A jump reaches a label (see [`Self::label`]). `Call` reaches a `Subprog` only (a `Call` to a `Funprog`, `Fmethod`
    /// or `Method` is a script error and resolves to nothing); `func NAME` reaches a `Funprog` or `Fmethod`. A call to
    /// another script resolves to nothing.
    #[cfg(test)]
    pub(crate) fn callee(
        &self,
        units: &[L4gUnit],
        caller: usize,
        callee: &L4gCallee,
        visibility: Option<&Visibility>,
    ) -> Option<usize> {
        if callee.script != L4gCallScript::Local {
            return None;
        }
        let map = match callee.kind {
            kind if kind.is_jump() => return self.label(units, caller, &callee.name, visibility),
            L4gCalleeKind::Call => &self.subprogs,
            _ => &self.functions,
        };
        map.get(&callee.name).copied()
    }

    /// The label `name` (upper case, without `$`) a jump made from unit `caller` reaches: a label of the caller's own
    /// program unit first, then, for a label outside every program unit, a label of the program units whose scope it
    /// shares (see [`Visibility`]; a handler label reached by `Onerrgo` may jump back into a label of that unit), then a
    /// label outside every program unit, never a label of any other program unit.
    pub(crate) fn label(
        &self,
        units: &[L4gUnit],
        caller: usize,
        name: &str,
        visibility: Option<&Visibility>,
    ) -> Option<usize> {
        let owner = units.get(caller)?.owner(caller);
        let find = |parent: Option<usize>| self.labels.get(&(parent, name.to_string())).copied();
        find(Some(owner))
            .or_else(|| visibility?.label(units, caller, name))
            .or_else(|| find(None))
    }
}
