use std::cmp::Ordering;

use preset_env_base::{version::Version, Versions};

const BROWSER_ANDROID: u8 = 0;
const BROWSER_BUN: u8 = 1;
const BROWSER_CHROME: u8 = 2;
const BROWSER_CHROME_ANDROID: u8 = 3;
const BROWSER_DENO: u8 = 4;
const BROWSER_EDGE: u8 = 5;
const BROWSER_ELECTRON: u8 = 6;
const BROWSER_FIREFOX: u8 = 7;
const BROWSER_FIREFOX_ANDROID: u8 = 8;
const BROWSER_HERMES: u8 = 9;
const BROWSER_IE: u8 = 10;
const BROWSER_IOS: u8 = 11;
const BROWSER_NODE: u8 = 12;
const BROWSER_OCULUS: u8 = 13;
const BROWSER_OPERA: u8 = 14;
const BROWSER_OPERA_ANDROID: u8 = 15;
const BROWSER_OPERA_MOBILE: u8 = 16;
const BROWSER_PHANTOM: u8 = 17;
const BROWSER_QUEST: u8 = 18;
const BROWSER_REACT_NATIVE: u8 = 19;
const BROWSER_RHINO: u8 = 20;
const BROWSER_SAFARI: u8 = 21;
const BROWSER_SAMSUNG: u8 = 22;

#[inline]
pub(crate) fn binary_search_str(
    pool: &str,
    offs: &[u16],
    lens: &[u8],
    query: &str,
) -> Option<usize> {
    let mut lo = 0;
    let mut hi = offs.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let off = offs[mid] as usize;
        let len = lens[mid] as usize;
        match pool[off..off + len].cmp(query) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some(mid),
        }
    }
    None
}

#[inline]
fn decode_compat_version(versions: &[[u8; 3]], ver_idx: usize) -> Version {
    let [maj, min, pat] = versions[ver_idx];
    Version {
        major: u32::from(maj),
        minor: u32::from(min),
        patch: u32::from(pat),
    }
}

#[inline]
fn lookup_compat_version(feature: &[u16], versions: &[[u8; 3]], browser_id: u8) -> Option<Version> {
    // Entries are sorted by browser_id (bits 0..5).
    for &packed in feature {
        let entry_browser = (packed & 0x1f) as u8;
        match entry_browser.cmp(&browser_id) {
            Ordering::Less => continue,
            Ordering::Equal => {
                return Some(decode_compat_version(versions, (packed >> 5) as usize))
            }
            Ordering::Greater => return None,
        }
    }
    None
}

pub(crate) fn should_enable_compat(
    target: &Versions,
    feature: &[u16],
    versions: &[[u8; 3]],
    default: bool,
) -> bool {
    if target.is_any_target() && feature.is_empty() {
        return default;
    }

    // `and_chr`, `and_ff`, and `op_mob` never appear in compat data, so if any
    // of them is specified in `target`, `feature` has `None` for that slot and
    // `preset_env_base::version::should_enable` enables the polyfill.
    if target.and_chr.is_some() || target.and_ff.is_some() || target.op_mob.is_some() {
        return true;
    }

    let targets: [(u8, Option<Version>); 23] = [
        (BROWSER_ANDROID, target.android),
        (BROWSER_BUN, target.bun),
        (BROWSER_CHROME, target.chrome),
        (BROWSER_CHROME_ANDROID, target.chrome_android),
        (BROWSER_DENO, target.deno),
        (BROWSER_EDGE, target.edge),
        (BROWSER_ELECTRON, target.electron),
        (BROWSER_FIREFOX, target.firefox),
        (BROWSER_FIREFOX_ANDROID, target.firefox_android),
        (BROWSER_HERMES, target.hermes),
        (BROWSER_IE, target.ie),
        (BROWSER_IOS, target.ios),
        (BROWSER_NODE, target.node),
        (BROWSER_OCULUS, target.oculus),
        (BROWSER_OPERA, target.opera),
        (BROWSER_OPERA_ANDROID, target.opera_android),
        (BROWSER_OPERA_MOBILE, target.opera_mobile),
        (BROWSER_PHANTOM, target.phantom),
        (BROWSER_QUEST, target.quest),
        (BROWSER_REACT_NATIVE, target.react_native),
        (BROWSER_RHINO, target.rhino),
        (BROWSER_SAFARI, target.safari),
        (BROWSER_SAMSUNG, target.samsung),
    ];

    targets
        .into_iter()
        .any(|(browser_id, maybe_target_version)| {
            maybe_target_version.is_some_and(|target_version| {
                let feature_version =
                    lookup_compat_version(feature, versions, browser_id).or_else(|| {
                        // Fall back to Chrome versions if Android browser data
                        // is missing,
                        // matching `preset_env_base::version::should_enable`.
                        if browser_id == BROWSER_ANDROID {
                            lookup_compat_version(feature, versions, BROWSER_CHROME)
                        } else {
                            None
                        }
                    });

                feature_version.map_or(true, |v| v > target_version)
            })
        })
}
