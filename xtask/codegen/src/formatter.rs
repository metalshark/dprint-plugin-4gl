//! Formatter stub generator: for each node of the grammar it writes a default `Format*` rule in the
//! formatter crate (only when the file does not exist yet; union rules are always rewritten), the
//! `mod.rs` files that import them, and `generated.rs` with the `AsFormat` and `IntoFormat`
//! boilerplate. Hand-written rules of nodes the grammar defines are never overwritten. A file under the
//! language folder that no node of the grammar names is deleted only when it carries the generator's header;
//! any other such file stops the run before anything is written, with the list of files, so hand-written work
//! is never removed silently.
//!
//! Vendored from Biome (`xtask/codegen/src/formatter.rs`), cut to one language. The Biome commit is
//! recorded in `THIRD_PARTY_NOTICES.md`. It differs from Biome's in having no git status check or staging
//! (`git2`): Biome refuses to overwrite a file with uncommitted changes, and this generator refuses to delete a
//! file it did not write. It also carries the node concept table of this language only.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet, VecDeque},
    fs::{File, create_dir_all, read_dir, read_to_string, remove_file},
    io::Write,
    path::{Path, PathBuf},
};

use crate::ast::load_ast;
use crate::ast_src::{Field, TokenKind};
use crate::glue::{GENERATED_BY, project_root, reformat_with_command, reformat_without_preamble};
use crate::language_kind::LanguageKind;
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

const COMMAND: &str = "cargo run -p xtask_codegen -- formatter";

struct ModuleIndex {
    root: PathBuf,
    modules: BTreeMap<PathBuf, BTreeSet<String>>,
    unused_files: HashSet<PathBuf>,
}

/// Whether the generator wrote `path`: its first line is the generated-file header.
fn carries_generated_header(path: &Path) -> bool {
    read_to_string(path).is_ok_and(|text| text.starts_with(&format!("//! {GENERATED_BY}")))
}

impl ModuleIndex {
    fn new(root: PathBuf, language: LanguageKind) -> Self {
        let mut unused_files = HashSet::new();
        let mut queue: VecDeque<_> = [root.join(language.to_string())].into();

        while let Some(dir) = queue.pop_front() {
            if !dir.exists() {
                continue;
            }

            let iter = read_dir(&dir)
                .unwrap_or_else(|err| panic!("failed to read '{}': {}", dir.display(), err));

            for entry in iter {
                let entry = entry.expect("failed to read DirEntry");

                let path = entry.path();
                let file_type = entry.file_type().unwrap_or_else(|err| {
                    panic!("failed to read file type of '{}': {}", path.display(), err)
                });

                if file_type.is_dir() {
                    queue.push_back(path);
                    continue;
                }

                unused_files.insert(path);
            }
        }

        Self {
            root,
            modules: BTreeMap::default(),
            unused_files,
        }
    }

    /// Add a new module to the index
    fn insert(&mut self, path: &Path) {
        self.unused_files.remove(path);

        // Walk up from the module file towards the root
        let mut parent = path.parent();
        let mut file_stem = path.file_stem();

        while let (Some(path), Some(stem)) = (parent, file_stem) {
            // Insert each module into its parent
            let stem = stem.to_str().unwrap().to_owned();
            self.modules.entry(path.into()).or_default().insert(stem);

            parent = path.parent();
            file_stem = path.file_stem();

            // Stop at the root directory
            if parent == Some(&self.root) {
                break;
            }
        }
    }

    /// Stops the run, before anything is written, when a file under the language folder is neither named by a
    /// node nor a `mod.rs` this run writes, and was not written by the generator. The files that carry the
    /// generator's header stay in the set that `print` deletes.
    fn refuse_hand_written_files(&mut self) {
        let mod_files: HashSet<PathBuf> =
            self.modules.keys().map(|dir| dir.join("mod.rs")).collect();
        let mut hand_written: Vec<_> = self
            .unused_files
            .iter()
            .filter(|file| !mod_files.contains(*file) && !carries_generated_header(file))
            .cloned()
            .collect();
        if hand_written.is_empty() {
            return;
        }
        hand_written.sort();
        let list: Vec<_> = hand_written
            .iter()
            .map(|file| format!("  {}", file.display()))
            .collect();
        panic!(
            "no node of the grammar names these files and they do not carry the generator's header, so \
             the generator will not delete them; move or delete them, or name a node after them:\n{}",
            list.join("\n")
        );
    }

    /// Create all the mod.rs files needed to import
    /// all the modules in the index up to the root
    fn print(mut self) {
        for (path, imports) in self.modules {
            let mut content = String::new();

            // The folder of a concept holds the rule modules; say which of them the generator writes again.
            if path.parent() != Some(&self.root) {
                content.push_str(if path.ends_with(NodeConcept::Union.as_str()) {
                    "//! The modules named below are generated too: the generator writes the union rules again on every run.\n\n"
                } else {
                    "//! The rule modules named below are hand-written: the generator creates each one once, when its file is missing, and never writes it again.\n\n"
                });
            }

            let stem = path.file_stem().unwrap().to_str().unwrap();
            for import in imports {
                // Clippy complains about child modules having the same
                // names as their parent, eg. js/name/name.rs
                if import == stem {
                    content.push_str("#[expect(clippy::module_inception)]\n");
                }

                content.push_str("pub(crate) mod ");
                content.push_str(&import);
                content.push_str(";\n");
            }

            let content = reformat_with_command(content, COMMAND).unwrap();

            let path = path.join("mod.rs");
            let mut file = File::create(&path).unwrap();
            file.write_all(content.as_bytes()).unwrap();
            drop(file);

            self.unused_files.remove(&path);
        }

        for file in self.unused_files {
            remove_file(&file)
                .unwrap_or_else(|err| panic!("failed to delete '{}': {}", file.display(), err));
        }
    }
}

enum NodeKind {
    Node { fields: Vec<Field> },
    List { separated: bool },
    Bogus,
    Union { variants: Vec<String> },
}

pub fn generate_formatters() {
    generate_formatter(LanguageKind::L4g);
}

fn generate_formatter(language_kind: LanguageKind) {
    let ast = load_ast(language_kind);

    // Store references to all the files created by the codegen
    // script to build the module import files
    let formatter_crate_path = project_root()
        .join("crates")
        .join(language_kind.formatter_crate_name());

    assert!(
        formatter_crate_path.exists(),
        "the formatter crate `{}` does not exist",
        formatter_crate_path.display()
    );

    let mut modules = ModuleIndex::new(formatter_crate_path.join("src"), language_kind);
    let mut format_impls =
        BoilerplateImpls::new(formatter_crate_path.join("src/generated.rs"), language_kind);

    // Build an unified iterator over all the AstNode types
    let names: Vec<_> = ast
        .nodes
        .into_iter()
        .map(|node| {
            (
                NodeKind::Node {
                    fields: node.fields,
                },
                node.name,
            )
        })
        .chain(ast.lists.into_iter().map(|(name, node)| {
            (
                NodeKind::List {
                    separated: node.separator.is_some(),
                },
                name,
            )
        }))
        .chain(ast.bogus.into_iter().map(|name| (NodeKind::Bogus, name)))
        .chain(ast.unions.into_iter().map(|node| {
            (
                NodeKind::Union {
                    variants: node.variants,
                },
                node.name,
            )
        }))
        .collect();

    // Index every module first, so that a stray file stops the run before anything is written
    for (kind, name) in &names {
        modules.insert(&name_to_module(kind, name, language_kind).as_path());
    }
    modules.refuse_hand_written_files();

    // Create a default implementation for these nodes only if
    // the file doesn't already exist
    for (kind, name) in names {
        let module = name_to_module(&kind, &name, language_kind);
        let path = module.as_path();

        let node_id = Ident::new(&name, Span::call_site());
        let format_id = Ident::new(&format!("Format{name}"), Span::call_site());

        let qualified_format_id = {
            let dialect = Ident::new(&module.dialect, Span::call_site());
            let concept = Ident::new(module.concept.as_str(), Span::call_site());
            let module = Ident::new(&module.name, Span::call_site());
            quote! { crate::#dialect::#concept::#module::#format_id }
        };

        format_impls.push(&kind, &node_id, &qualified_format_id);

        // Union nodes except for AnyFunction and AnyClass have a generated
        // implementation, the codegen will always overwrite any existing file
        let allow_overwrite = matches!(kind, NodeKind::Union { .. });

        if !allow_overwrite && path.exists() {
            continue;
        }

        let dir = path.parent().unwrap();
        create_dir_all(dir).unwrap();

        let syntax_crate_ident = language_kind.syntax_crate_ident();
        let formatter_ident = language_kind.formatter_ident();
        let formatter_context_ident = language_kind.format_context_ident();

        // Generate a default implementation of Format/FormatNode using format_list on
        // non-separated lists, format on the wrapped node for unions and
        // format_verbatim for all the other nodes
        let tokens = match kind {
            NodeKind::List { separated: false } => quote! {
                use crate::prelude::*;
                use #syntax_crate_ident::#node_id;

                #[derive(Debug, Clone, Default)]
                pub(crate) struct #format_id;

                impl FormatRule<#node_id> for #format_id {
                    type Context = #formatter_context_ident;

                    fn fmt(&self, node: &#node_id, f: &mut #formatter_ident) -> FormatResult<()> {
                        f.join().entries(node.iter().formatted()).finish()
                    }
                }
            },
            // A separated list writes each element and the separator after it.
            NodeKind::List { .. } => quote! {
                use crate::prelude::*;
                use biome_formatter::write;
                use #syntax_crate_ident::#node_id;

                #[derive(Debug, Clone, Default)]
                pub(crate) struct #format_id;

                impl FormatRule<#node_id> for #format_id {
                    type Context = #formatter_context_ident;

                    fn fmt(&self, node: &#node_id, f: &mut #formatter_ident) -> FormatResult<()> {
                        for element in node.elements() {
                            write!(f, [element.node().ok().format()])?;
                            write!(f, [element.trailing_separator().ok().flatten().format()])?;
                        }
                        Ok(())
                    }
                }
            },
            // A node writes its fields in order. A layout that needs more is written by hand over this file.
            NodeKind::Node { fields } => {
                let fields_id = Ident::new(&format!("{name}Fields"), Span::call_site());
                // A labelled alternation of tokens (`scope: ('local' | 'global')`) is a field under its label, the
                // way the node generator names it; every other token is `<name>_token`.
                let names: Vec<_> = fields
                    .iter()
                    .map(|field| match field {
                        Field::Token {
                            name,
                            kind: TokenKind::Many(_),
                            ..
                        } => Ident::new(name, Span::call_site()),
                        _ => field.method_name(language_kind),
                    })
                    .collect();
                let parts: Vec<_> = fields
                    .iter()
                    .zip(&names)
                    .map(|(field, field_name)| {
                        let optional = match field {
                            Field::Token { optional, .. } | Field::Node { optional, .. } => {
                                *optional
                            }
                        };
                        // A list is never optional or missing: the node returns it without a result.
                        let is_list =
                            matches!(field, Field::Node { ty, .. } if ty.ends_with("List"));
                        if optional || is_list {
                            quote! { #field_name.format() }
                        } else {
                            quote! { #field_name.ok().format() }
                        }
                    })
                    .collect();
                if fields.is_empty() {
                    quote! {
                        use crate::prelude::*;
                        use #syntax_crate_ident::{#node_id, #fields_id};

                        #[derive(Debug, Clone, Default)]
                        pub(crate) struct #format_id;

                        impl FormatNodeRule<#node_id> for #format_id {
                            fn fmt_fields(&self, node: &#node_id, _f: &mut #formatter_ident) -> FormatResult<()> {
                                let #fields_id {} = node.as_fields();
                                Ok(())
                            }
                        }
                    }
                } else {
                    quote! {
                        use crate::prelude::*;
                        use biome_formatter::write;
                        use #syntax_crate_ident::{#node_id, #fields_id};

                        #[derive(Debug, Clone, Default)]
                        pub(crate) struct #format_id;

                        impl FormatNodeRule<#node_id> for #format_id {
                            fn fmt_fields(&self, node: &#node_id, f: &mut #formatter_ident) -> FormatResult<()> {
                                let #fields_id { #(#names),* } = node.as_fields();
                                write!(f, [#(#parts),*])
                            }
                        }
                    }
                }
            }
            NodeKind::Bogus => {
                quote! {
                    use crate::FormatBogusNodeRule;
                    use #syntax_crate_ident::#node_id;

                    #[derive(Debug, Clone, Default)]
                    pub(crate) struct #format_id;

                    impl FormatBogusNodeRule<#node_id> for #format_id {
                    }
                }
            }
            NodeKind::Union { variants } => {
                // For each variant of the union call to_format_element on the wrapped node
                let match_arms: Vec<_> = variants
                    .into_iter()
                    .map(|variant| {
                        let variant = Ident::new(&variant, Span::call_site());
                        quote! { #node_id::#variant(node) => node.format().fmt(f), }
                    })
                    .collect();

                quote! {
                    use crate::prelude::*;
                    use #syntax_crate_ident::#node_id;

                    #[derive(Debug, Clone, Default)]
                    pub(crate) struct #format_id;

                    impl FormatRule<#node_id> for #format_id {
                        type Context = #formatter_context_ident;

                        fn fmt(&self, node: &#node_id, f: &mut #formatter_ident) -> FormatResult<()> {
                            match node {
                                #( #match_arms )*
                            }
                        }
                    }
                }
            }
        };

        let tokens = if allow_overwrite {
            reformat_with_command(tokens, COMMAND).unwrap()
        } else {
            reformat_without_preamble(tokens).unwrap()
        };

        let mut file = File::create(&path).unwrap();
        file.write_all(tokens.as_bytes()).unwrap();
        drop(file);
    }

    modules.print();
    format_impls.print();
}

struct BoilerplateImpls {
    language: LanguageKind,
    path: PathBuf,
    impls: Vec<TokenStream>,
}

impl BoilerplateImpls {
    fn new(file_name: PathBuf, language: LanguageKind) -> Self {
        Self {
            path: file_name,
            impls: vec![],
            language,
        }
    }

    fn push(&mut self, kind: &NodeKind, node_id: &Ident, format_id: &TokenStream) {
        let syntax_crate_ident = self.language.syntax_crate_ident();
        let formatter_ident = self.language.formatter_ident();
        let formatter_context_ident = self.language.format_context_ident();

        let format_rule_impl = match kind {
            NodeKind::List { .. } | NodeKind::Union { .. } => quote!(),
            kind => {
                let rule = if matches!(kind, NodeKind::Bogus) {
                    Ident::new("FormatBogusNodeRule", Span::call_site())
                } else {
                    Ident::new("FormatNodeRule", Span::call_site())
                };

                quote! {
                    impl FormatRule<#syntax_crate_ident::#node_id> for #format_id {
                       type Context = #formatter_context_ident;
                        #[inline(always)]
                        fn fmt(&self, node: &#syntax_crate_ident::#node_id, f: &mut #formatter_ident) -> FormatResult<()> {
                            #rule::<#syntax_crate_ident::#node_id>::fmt(self, node, f)
                        }
                    }
                }
            }
        };

        self.impls.push(quote! {
            #format_rule_impl

            impl AsFormat<#formatter_context_ident> for #syntax_crate_ident::#node_id {
                type Format<'a> = FormatRefWithRule<'a, #syntax_crate_ident::#node_id, #format_id>;

                fn format(&self) -> Self::Format<'_> {
                    FormatRefWithRule::new(self, #format_id::default())
                }
            }

            impl IntoFormat<#formatter_context_ident> for #syntax_crate_ident::#node_id {
                type Format = FormatOwnedWithRule<#syntax_crate_ident::#node_id, #format_id>;

                fn into_format(self) -> Self::Format {
                    FormatOwnedWithRule::new(self, #format_id::default())
                }
            }
        });
    }

    fn print(self) {
        let impls = self.impls;

        let formatter_ident = self.language.formatter_ident();
        let formatter_context_ident = self.language.format_context_ident();

        let tokens = quote! {
            #![allow(clippy::use_self)]
            #![expect(clippy::default_constructed_unit_structs)]
            use crate::{AsFormat, IntoFormat, FormatNodeRule, FormatBogusNodeRule, #formatter_ident, #formatter_context_ident};
            use biome_formatter::{FormatRefWithRule, FormatOwnedWithRule, FormatRule, FormatResult};

            #( #impls )*
        };

        let content = reformat_with_command(tokens, COMMAND).unwrap();
        let mut file = File::create(&self.path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
    }
}

enum NodeConcept {
    Bogus,
    List,
    Union,
    /// - auxiliary (everything else)
    Auxiliary,
}

impl NodeConcept {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Bogus => "bogus",
            Self::List => "lists",
            Self::Union => "any",
            Self::Auxiliary => "auxiliary",
        }
    }
}

struct NodeModuleInformation {
    language: LanguageKind,
    /// The folder under `src` that holds the language, named after the language.
    dialect: String,
    concept: NodeConcept,
    name: String,
}

impl NodeModuleInformation {
    fn as_path(&self) -> PathBuf {
        project_root()
            .join("crates")
            .join(self.language.formatter_crate_name())
            .join("src")
            .join(&self.dialect)
            .join(self.concept.as_str())
            .join(format!("{}.rs", self.name))
    }
}

fn get_node_concept(kind: &NodeKind) -> NodeConcept {
    match kind {
        NodeKind::Bogus => NodeConcept::Bogus,
        NodeKind::List { .. } => NodeConcept::List,
        NodeKind::Union { .. } => NodeConcept::Union,
        NodeKind::Node { .. } => NodeConcept::Auxiliary,
    }
}

/// Convert an AstNode name to a path / Rust module name
fn name_to_module(kind: &NodeKind, in_name: &str, language: LanguageKind) -> NodeModuleInformation {
    let mut upper_case_indices = in_name.match_indices(|c: char| c.is_uppercase());

    assert!(matches!(upper_case_indices.next(), Some((0, _))));

    let (second_upper_start, _) = upper_case_indices.next().expect("Node name malformed");
    let (mut dialect_prefix, mut name) = in_name.split_at(second_upper_start);

    // AnyL4gX
    if dialect_prefix == "Any" {
        let (third_upper_start, _) = upper_case_indices.next().expect("Node name malformed");
        (dialect_prefix, name) = name.split_at(third_upper_start - dialect_prefix.len());
    }

    assert_eq!(
        dialect_prefix, "L4g",
        "node `{in_name}` does not start with the language prefix `L4g`"
    );
    let dialect = language.to_string();

    // Classify nodes by concept
    let concept = get_node_concept(kind);

    // Convert the names from CamelCase to snake_case
    let mut stem = String::new();
    for (index, char) in name.chars().enumerate() {
        if char.is_lowercase() {
            stem.push(char);
        } else {
            if index > 0 {
                stem.push('_');
            }
            for char in char.to_lowercase() {
                stem.push(char);
            }
        }
    }

    // "type" and "enum" are Rust keywords, add the language prefix
    // to these modules to avoid parsing errors
    let stem = match stem.as_str() {
        "type" | "enum" => format!("{dialect}_{stem}"),
        _ => stem,
    };

    NodeModuleInformation {
        name: stem,
        language,
        dialect,
        concept,
    }
}

impl LanguageKind {
    fn formatter_ident(&self) -> Ident {
        let name = match self {
            Self::L4g => "L4gFormatter",
        };

        Ident::new(name, Span::call_site())
    }

    fn format_context_ident(&self) -> Ident {
        let name = match self {
            Self::L4g => "L4gFormatContext",
        };

        Ident::new(name, Span::call_site())
    }

    fn formatter_crate_name(&self) -> String {
        format!("biome_{self}_formatter")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module_name(node: &str) -> String {
        name_to_module(
            &NodeKind::Node { fields: Vec::new() },
            node,
            LanguageKind::L4g,
        )
        .name
    }

    #[test]
    fn module_names_are_snake_case() {
        assert_eq!(module_name("L4gAliasBinding"), "alias_binding");
    }

    #[test]
    fn keyword_module_names_take_the_language_prefix() {
        assert_eq!(module_name("L4gType"), "l4g_type");
    }

    #[test]
    #[should_panic(expected = "does not start with the language prefix")]
    fn unknown_prefix_is_an_error() {
        module_name("JsFoo");
    }

    #[test]
    fn only_a_file_with_the_header_counts_as_generated() {
        let dir = std::env::temp_dir().join(format!("xtask_codegen_header_{}", std::process::id()));
        create_dir_all(&dir).unwrap();
        let generated = dir.join("generated.rs");
        let written = dir.join("written.rs");
        std::fs::write(&generated, format!("//! {GENERATED_BY} Run 'x'.\n")).unwrap();
        std::fs::write(&written, "//! Hand written.\n").unwrap();
        assert!(carries_generated_header(&generated));
        assert!(!carries_generated_header(&written));
        assert!(!carries_generated_header(&dir.join("missing.rs")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
