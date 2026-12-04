//! Declared names, for `identifierCase: declaration`.

use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxNode, TextSize};

use biome_string_case::StrLikeExtension;
use rustc_hash::FxHashMap;

/// The names a script declares, each with the spelling of its first declaration in its scope: a later declaration of
/// the same name in another case does not replace it. A name is looked up by its ASCII lower case.
#[derive(Debug, Default)]
pub(crate) struct Declared {
    /// The names declared outside every program unit: the units themselves and the labels.
    global: FxHashMap<String, String>,
    /// The names a program unit declares (its parameters and declarators), by the start of the unit.
    units: FxHashMap<TextSize, FxHashMap<String, String>>,
}

fn unit_of(node: &L4gSyntaxNode) -> Option<TextSize> {
    node.ancestors()
        .find(|n| n.kind() == L4G_SUBPROG_STATEMENT)
        .map(|n| n.text_trimmed_range().start())
}

impl Declared {
    pub(crate) fn collect(root: &L4gSyntaxNode) -> Self {
        let mut declared = Self::default();
        for node in root.descendants() {
            match node.kind() {
                L4G_DECLARATOR => {
                    if let Some(name) = node.first_child().and_then(|n| n.first_token()) {
                        declared.add(unit_of(&node), name.text_trimmed());
                    }
                }
                L4G_MASK_DECLARATOR => {
                    if let Some(name) = node
                        .first_child()
                        .filter(|n| n.kind() == L4G_NAME_REFERENCE)
                        && let Some(t) = name.first_token()
                    {
                        declared.add(unit_of(&node), t.text_trimmed());
                    }
                }
                L4G_PARAMETER_LIST => {
                    for name in node.children().filter(|n| n.kind() == L4G_NAME_BINDING) {
                        if let Some(t) = name.first_token() {
                            declared.add(unit_of(&node), t.text_trimmed());
                        }
                    }
                }
                L4G_SUBPROG_STATEMENT => {
                    if let Some(name) = node.children().find(|n| n.kind() == L4G_NAME_BINDING)
                        && let Some(t) = name.first_token()
                    {
                        declared.add(None, t.text_trimmed());
                    }
                }
                L4G_LABEL_STATEMENT => {
                    // A label is `$LABEL` or a bare name, and both spellings refer to it, so it is kept without the
                    // `$`.
                    if let Some(t) = node.first_token() {
                        declared.add(None, t.text_trimmed().trim_start_matches('$'));
                    }
                }
                _ => {}
            }
        }
        declared
    }

    /// Declares `name` in the program unit that starts at `unit`, or outside every unit.
    fn add(&mut self, unit: Option<TextSize>, name: &str) {
        let names = match unit {
            Some(u) => self.units.entry(u).or_default(),
            None => &mut self.global,
        };
        let key = name.to_ascii_lowercase_cow();
        if !names.contains_key(&*key) {
            names.insert(key.into_owned(), name.to_string());
        }
    }

    /// The spelling `name` was declared with, in the unit that holds `node` or else outside every unit.
    pub(crate) fn lookup(&self, node: &L4gSyntaxNode, name: &str) -> Option<&str> {
        let key = name.to_ascii_lowercase_cow();
        if let Some(u) = unit_of(node)
            && let Some(found) = self.units.get(&u).and_then(|m| m.get(&*key))
        {
            return Some(found);
        }
        self.global.get(&*key).map(String::as_str)
    }
}
