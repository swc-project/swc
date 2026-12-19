use bytes_str::BytesStr;
use serde::{Deserialize, Serialize};
use swc_ecma_transforms_react::{Options as ReactOptions, Runtime};

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// https://www.typescriptlang.org/tsconfig#verbatimModuleSyntax
    #[serde(default)]
    pub verbatim_module_syntax: bool,

    /// Native class properties support
    #[serde(default)]
    pub native_class_properties: bool,

    /// https://www.typescriptlang.org/tsconfig/#importsNotUsedAsValues
    #[serde(default)]
    pub import_not_used_as_values: ImportsNotUsedAsValues,

    /// Don't create `export {}`.
    /// By default, strip creates `export {}` for modules to preserve module
    /// context.
    ///
    /// https://github.com/swc-project/swc/issues/1698
    #[serde(default)]
    pub no_empty_export: bool,

    #[serde(default)]
    pub import_export_assign_config: TsImportExportAssignConfig,

    /// Disables additional inlining of non-const enum member reads within
    /// the same module. Enum initializers still follow TypeScript's constant
    /// evaluation rules.
    ///
    /// Defaults to false.
    #[serde(default)]
    pub ts_enum_is_mutable: bool,

    /// Indicates that the input AST was parsed from Flow syntax.
    ///
    /// Set this when reusing the strip pass with
    /// `swc_ecma_parser::Syntax::Flow(...)` so Flow-only post-processing runs
    /// after type stripping. Leave this disabled for TypeScript and plain
    /// JavaScript inputs to avoid extra overhead on the common path.
    #[serde(skip)]
    pub flow_syntax: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TsxConfig {
    /// The configured JSX runtime. File directives take precedence.
    #[serde(default)]
    pub runtime: Option<Runtime>,

    /// Element factory for the classic runtime.
    #[serde(default)]
    pub pragma: Option<BytesStr>,

    /// Fragment factory for the classic runtime.
    #[serde(default)]
    pub pragma_frag: Option<BytesStr>,
}

impl From<&ReactOptions> for TsxConfig {
    fn from(options: &ReactOptions) -> Self {
        Self {
            runtime: options.runtime,
            pragma: options.pragma.clone(),
            pragma_frag: options.pragma_frag.clone(),
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TsImportExportAssignConfig {
    ///  - Rewrite `import foo = require("foo")` to `var foo = require("foo")`
    ///  - Rewrite `export =` to `module.exports = `
    ///
    /// Note: This option is deprecated as all CJS/AMD/UMD can handle it
    /// themselves.
    #[default]
    Classic,

    /// preserve for CJS/AMD/UMD
    Preserve,

    /// Rewrite `import foo = require("foo")` to
    /// ```javascript
    /// import { createRequire as _createRequire } from "module";
    /// const __require = _createRequire(import.meta.url);
    /// const foo = __require("foo");
    /// ```
    ///
    /// Report error for `export =`
    NodeNext,

    /// Both `import =` and `export =` are disabled.
    /// An error will be reported if an import/export assignment is found.
    EsNext,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportsNotUsedAsValues {
    #[serde(rename = "remove")]
    #[default]
    Remove,
    #[serde(rename = "preserve")]
    Preserve,
}
