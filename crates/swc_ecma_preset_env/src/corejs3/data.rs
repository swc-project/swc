//! Compact static lookup tables for `core-js@3` compatibility, entries,
//! module versions, and builtin definitions.

use preset_env_base::{version::Version, Versions};

use crate::util::{binary_search_str, should_enable_compat};

include!(concat!(env!("OUT_DIR"), "/corejs3_data.rs"));

pub static POSSIBLE_GLOBAL_OBJECTS: &[&str] = &["global", "globalThis", "self", "window"];

#[inline]
pub(super) fn module_name(id: u16) -> &'static str {
    let idx = id as usize;
    pool_str(MODULE_NAME_OFFS[idx], MODULE_NAME_LENS[idx])
}

#[inline]
pub(super) fn module_id_by_name(name: &str) -> Option<u16> {
    binary_search_str(STR_POOL, MODULE_NAME_OFFS, MODULE_NAME_LENS, name).map(|idx| idx as u16)
}

pub(super) fn entries_get(name: &str) -> Option<&'static [u16]> {
    let mut ns = 0usize;
    let mut suffix = name;
    for (idx, &prefix) in ENTRY_PREFIXES.iter().enumerate().skip(1) {
        if let Some(rest) = name.strip_prefix(prefix) {
            ns = idx;
            suffix = rest;
            break;
        }
    }
    let start = ENTRY_NS_OFFSETS[ns] as usize;
    let end = ENTRY_NS_OFFSETS[ns + 1] as usize;
    let rel = binary_search_str(
        STR_POOL,
        &ENTRY_SUFFIX_OFFS[start..end],
        &ENTRY_SUFFIX_LENS[start..end],
        suffix,
    )?;
    let list_id = ENTRY_LIST_IDS[start + rel] as usize;
    let m_start = ENTRY_LIST_OFFSETS[list_id] as usize;
    let m_end = ENTRY_LIST_OFFSETS[list_id + 1] as usize;
    Some(&ENTRY_MODULES[m_start..m_end])
}

#[inline]
pub(super) fn module_version(id: u16) -> Option<Version> {
    let (minor, patch) = MODULE_VERSIONS[id as usize];
    if minor == u8::MAX && patch == u8::MAX {
        None
    } else {
        Some(Version {
            major: 3,
            minor: u32::from(minor),
            patch: u32::from(patch),
        })
    }
}

pub(super) fn esnext_fallback(id: u16) -> Option<u16> {
    module_version(id)?;
    let base_name = module_name(id).strip_prefix("es.")?;
    let esnext_name = format!("esnext.{base_name}");
    let esnext_id = module_id_by_name(&esnext_name)?;
    module_version(esnext_id)?;
    Some(esnext_id)
}

#[inline]
pub(super) fn compat_entries(id: u16) -> &'static [u16] {
    let idx = id as usize;
    let start = COMPAT_OFFSETS[idx] as usize;
    let end = COMPAT_OFFSETS[idx + 1] as usize;
    &COMPAT_ENTRIES[start..end]
}

#[inline]
pub(super) fn should_enable(target: &Versions, feature: &[u16], default: bool) -> bool {
    should_enable_compat(target, feature, COMPAT_VERSIONS, default)
}

pub(super) fn builtin_types_get(query: &str) -> Option<&'static [u16]> {
    let idx = binary_search_str(STR_POOL, BUILTIN_TYPE_OFFS, BUILTIN_TYPE_LENS, query)?;
    let start = BUILTIN_TYPE_GSTARTS[idx] as usize;
    let len = BUILTIN_TYPE_GLENS[idx] as usize;
    Some(&BUILTIN_GLOBALS[start..start + len])
}

pub(super) fn instance_properties_get(query: &str) -> Option<&'static [u16]> {
    let idx = binary_search_str(STR_POOL, INSTANCE_PROP_OFFS, INSTANCE_PROP_LENS, query)?;
    let start = INSTANCE_PROP_GSTARTS[idx] as usize;
    let len = INSTANCE_PROP_GLENS[idx] as usize;
    Some(&BUILTIN_GLOBALS[start..start + len])
}

pub(super) fn static_property_get(obj: &str, prop: &str) -> Option<&'static [u16]> {
    let outer_idx = binary_search_str(STR_POOL, STATIC_OUTER_OFFS, STATIC_OUTER_LENS, obj)?;
    let o_start = STATIC_OUTER_STARTS[outer_idx] as usize;
    let o_end = o_start + STATIC_OUTER_COUNTS[outer_idx] as usize;
    let rel = binary_search_str(
        STR_POOL,
        &STATIC_PROP_OFFS[o_start..o_end],
        &STATIC_PROP_LENS[o_start..o_end],
        prop,
    )?;
    let idx = o_start + rel;
    let g_start = STATIC_PROP_GSTARTS[idx] as usize;
    let g_len = STATIC_PROP_GLENS[idx] as usize;
    Some(&BUILTIN_GLOBALS[g_start..g_start + g_len])
}

#[inline]
pub(super) fn common_iterators() -> &'static [u16] {
    COMMON_ITERATORS
}

#[inline]
pub(super) fn promise_dependencies() -> &'static [u16] {
    PROMISE_DEPENDENCIES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_esnext_fallback() {
        let id = module_id_by_name("es.object.group-by").unwrap();
        let result = esnext_fallback(id).map(module_name);
        assert_eq!(result, Some("esnext.object.group-by"));

        assert_eq!(module_id_by_name("es.nonexistent.module"), None);

        let esnext_id = module_id_by_name("esnext.object.group-by").unwrap();
        assert_eq!(esnext_fallback(esnext_id), None);
    }
}
