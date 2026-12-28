use std::sync::Arc;

use indexmap::IndexSet;
use preset_env_base::{version::Version, Versions};
use rustc_hash::FxBuildHasher;
use swc_atoms::atom;
use swc_common::DUMMY_SP;
use swc_ecma_ast::*;
use swc_ecma_visit::{noop_visit_mut_type, VisitMut};

use super::data;

#[derive(Debug)]
pub struct Entry {
    is_any_target: bool,
    target: Arc<Versions>,
    corejs_version: Version,
    imports: IndexSet<u16, FxBuildHasher>,
    remove_regenerator: bool,
}

impl Entry {
    pub fn new(target: Arc<Versions>, corejs_version: Version, remove_regenerator: bool) -> Self {
        assert_eq!(corejs_version.major, 3);

        Entry {
            is_any_target: target.is_any_target(),
            target,
            corejs_version,
            imports: Default::default(),
            remove_regenerator,
        }
    }

    pub fn into_imports(self) -> IndexSet<&'static str, FxBuildHasher> {
        self.imports.into_iter().map(data::module_name).collect()
    }

    /// Add imports.
    /// Returns true if it's replaced.
    fn add(&mut self, src: &str) -> bool {
        let Entry {
            is_any_target,
            target,
            corejs_version,
            remove_regenerator,
            ..
        } = self;

        if *remove_regenerator && src == "regenerator-runtime/runtime.js" {
            return true;
        }

        if let Some(features) = data::entries_get(src) {
            self.imports.extend(features.iter().copied().filter(|&id| {
                if !*is_any_target {
                    let feature = data::compat_entries(id);
                    if !feature.is_empty() && !data::should_enable(target, feature, true) {
                        return false;
                    }
                }

                if let Some(version) = data::module_version(id) {
                    return version <= *corejs_version;
                }

                true
            }));

            true
        } else {
            false
        }
    }
}

impl VisitMut for Entry {
    noop_visit_mut_type!();

    fn visit_mut_import_decl(&mut self, i: &mut ImportDecl) {
        let remove = i.specifiers.is_empty() && self.add(&i.src.value.to_string_lossy());

        if remove {
            i.src.span = DUMMY_SP;
            i.src.value = atom!("").into();
        }
    }
}
