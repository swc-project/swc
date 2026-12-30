//! Comment filtering options shared by the JavaScript minifier and the
//! compiler.
//!
//! This type lives in `swc_config`, not in `swc_ecma_minifier`, because the
//! compiler (`swc` and `swc_compiler_base`) filters comments of every output,
//! also when it is built without the minifier. `swc_ecma_minifier::js`
//! re-exports it, so the old path continues to work.

use serde::{Deserialize, Serialize};

use crate::regex_js::CachedJsRegex;

/// Selects the comments to keep or to extract.
///
/// `jsc.minify.format.comments` and `extractComments` use this type.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum JsMinifyCommentOption {
    /// Keep legal comments (`@license`, `@preserve`, `/*!`, ...) and, if
    /// annotations are preserved, annotation comments such as `__PURE__`.
    #[serde(rename = "some")]
    #[default]
    PreserveSomeComments,
    /// Keep all comments.
    #[serde(rename = "all")]
    PreserveAllComments,
    /// Keep the comments whose text matches the regex.
    #[serde(untagged)]
    PreserveRegexComments { regex: CachedJsRegex },
}
