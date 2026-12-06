use biome_analyze::RegistryVisitor;
use biome_l4g_syntax::L4gLanguage;

/// Records every rule of the crate in `registry`.
pub fn visit_registry<V: RegistryVisitor<L4gLanguage>>(registry: &mut V) {
    registry.record_category::<crate::lint::Lint>();
}
