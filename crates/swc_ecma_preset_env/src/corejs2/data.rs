//! Compact static lookup tables for `core-js@2` compatibility and builtin
//! definitions.

use preset_env_base::Versions;

use crate::util::{binary_search_str, should_enable_compat};

include!(concat!(env!("OUT_DIR"), "/corejs2_data.rs"));

#[inline]
pub(super) fn module_name(id: u8) -> &'static str {
    let idx = id as usize;
    pool_str(MODULE_NAME_OFFS[idx], MODULE_NAME_LENS[idx])
}

#[inline]
pub(super) fn compat_entries(id: u8) -> &'static [u16] {
    let idx = id as usize;
    let start = COMPAT_OFFSETS[idx] as usize;
    let end = COMPAT_OFFSETS[idx + 1] as usize;
    &COMPAT_ENTRIES[start..end]
}

#[inline]
pub(super) fn should_enable(target: &Versions, feature: &[u16], default: bool) -> bool {
    should_enable_compat(target, feature, COMPAT_VERSIONS, default)
}

pub(super) fn builtin_types_get(query: &str) -> Option<&'static [u8]> {
    let idx = binary_search_str(STR_POOL, BUILTIN_TYPE_OFFS, BUILTIN_TYPE_LENS, query)?;
    let start = BUILTIN_TYPE_GSTARTS[idx] as usize;
    let len = BUILTIN_TYPE_GLENS[idx] as usize;
    Some(&LIST_STORE[start..start + len])
}

pub(super) fn instance_properties_get(query: &str) -> Option<&'static [u8]> {
    let idx = binary_search_str(STR_POOL, INSTANCE_PROP_OFFS, INSTANCE_PROP_LENS, query)?;
    let start = INSTANCE_PROP_GSTARTS[idx] as usize;
    let len = INSTANCE_PROP_GLENS[idx] as usize;
    Some(&LIST_STORE[start..start + len])
}

pub(super) fn static_property_get(obj: &str, prop: &str) -> Option<&'static [u8]> {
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
    let l_start = STATIC_PROP_GSTARTS[idx] as usize;
    let l_len = STATIC_PROP_GLENS[idx] as usize;
    Some(&LIST_STORE[l_start..l_start + l_len])
}

#[inline]
pub(super) fn has_static_properties(obj: &str) -> bool {
    binary_search_str(STR_POOL, STATIC_OUTER_OFFS, STATIC_OUTER_LENS, obj).is_some()
}
