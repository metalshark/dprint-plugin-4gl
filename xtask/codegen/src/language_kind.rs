//! The language the grammar generator emits code for.
//!
//! Vendored from Biome (`xtask/codegen/src/language_kind.rs`), cut to the one language of this
//! repository. See `THIRD_PARTY_NOTICES.md` for the Biome commit.

use crate::kind_src::KindsSrc;
use crate::l4g_kinds_src::L4G_KINDS_SRC;
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};

pub const LANGUAGE_PREFIXES: [&str; 1] = ["l4g_"];

#[derive(Debug, Eq, Copy, Clone, PartialEq)]
pub enum LanguageKind {
    L4g,
}

impl std::fmt::Display for LanguageKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::L4g => write!(f, "l4g"),
        }
    }
}

impl LanguageKind {
    pub(crate) fn syntax_kind(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxKind");
        quote! { #ident }
    }

    pub(crate) fn syntax_factory(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxFactory");
        quote! { #ident }
    }

    pub(crate) fn syntax_node(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxNode");
        quote! { #ident }
    }

    pub(crate) fn syntax_element(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxElement");
        quote! { #ident }
    }

    pub(crate) fn syntax_token(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxToken");
        quote! { #ident }
    }

    pub(crate) fn syntax_element_children(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxElementChildren");
        quote! { #ident }
    }

    pub(crate) fn syntax_list(&self) -> TokenStream {
        let ident = format_ident!("L4gSyntaxList");
        quote! { #ident }
    }

    pub(crate) fn language(&self) -> TokenStream {
        let ident = format_ident!("L4gLanguage");
        quote! { #ident }
    }

    pub(crate) fn syntax_crate_ident(&self) -> Ident {
        Ident::new(self.syntax_crate_name().as_str(), Span::call_site())
    }

    pub fn syntax_crate_name(&self) -> String {
        format!("biome_{self}_syntax")
    }

    pub fn factory_crate_name(&self) -> String {
        format!("biome_{self}_factory")
    }

    pub fn kinds(&self) -> KindsSrc<'_> {
        match self {
            Self::L4g => L4G_KINDS_SRC,
        }
    }

    pub fn load_grammar(&self) -> &'static str {
        match self {
            Self::L4g => include_str!("../l4g.ungram"),
        }
    }
}
