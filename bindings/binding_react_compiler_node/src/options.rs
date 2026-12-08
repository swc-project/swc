//! The `options` argument of `lint` / `lintSync`.
//!
//! The JSON shape follows `reactCompiler` in `.swcrc` (see
//! `swc::config::ReactCompilerConfig`), but contains only the options that
//! change which diagnostics the compiler reports. This crate does not depend
//! on the `swc` crate, so the types are declared here again.

use serde::Deserialize;
use swc_ecma_react_compiler::PluginOptions;

/// Options that `lint` / `lintSync` accept. An unset field keeps the
/// compiler default.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LintOptions {
    /// Let Flow suppression comments (`$FlowFixMe` and similar) opt a
    /// function out of compilation. Compiler default: `true`.
    /// `eslint-plugin-react-hooks` sets `false`.
    #[serde(default)]
    pub flow_suppressions: Option<bool>,

    /// Overrides for the compiler's `environment` options.
    #[serde(default)]
    pub environment: Option<LintEnvironmentOptions>,
}

/// The subset of the compiler's `environment` options that `.swcrc` also
/// accepts in `reactCompiler.environment`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LintEnvironmentOptions {
    #[serde(default)]
    pub enable_function_outlining: Option<bool>,
    #[serde(default)]
    pub validate_exhaustive_memoization_dependencies: Option<bool>,
    #[serde(default)]
    pub validate_hooks_usage: Option<bool>,
    #[serde(default)]
    pub validate_no_set_state_in_effects: Option<bool>,
    #[serde(default)]
    pub validate_static_components: Option<bool>,
    #[serde(default)]
    pub validate_no_impure_functions_in_render: Option<bool>,
    /// Babel spells this option with `JSX` in upper case.
    #[serde(default, rename = "validateNoJSXInTryStatements")]
    pub validate_no_jsx_in_try_statements: Option<bool>,
    #[serde(default)]
    pub validate_no_freezing_known_mutable_functions: Option<bool>,
    #[serde(default)]
    pub validate_no_derived_computations_in_effects: Option<bool>,
    /// `null` disables the validation. `[]` enables it with no allowed names.
    #[serde(default)]
    pub validate_no_capitalized_calls: Option<Vec<String>>,
}

impl LintOptions {
    /// Returns the compiler's default options with the set fields of `self`
    /// applied.
    pub fn into_plugin_options(self) -> PluginOptions {
        let mut options = swc_ecma_react_compiler::default_plugin_options();

        if let Some(flow_suppressions) = self.flow_suppressions {
            options.flow_suppressions = flow_suppressions;
        }
        if let Some(environment) = self.environment {
            environment.apply_to(&mut options);
        }

        options
    }
}

impl LintEnvironmentOptions {
    fn apply_to(self, options: &mut PluginOptions) {
        let env = &mut options.environment;

        if let Some(value) = self.enable_function_outlining {
            env.enable_function_outlining = value;
        }
        if let Some(value) = self.validate_exhaustive_memoization_dependencies {
            env.validate_exhaustive_memoization_dependencies = value;
        }
        if let Some(value) = self.validate_hooks_usage {
            env.validate_hooks_usage = value;
        }
        if let Some(value) = self.validate_no_set_state_in_effects {
            env.validate_no_set_state_in_effects = value;
        }
        if let Some(value) = self.validate_static_components {
            env.validate_static_components = value;
        }
        if let Some(value) = self.validate_no_impure_functions_in_render {
            env.validate_no_impure_functions_in_render = value;
        }
        if let Some(value) = self.validate_no_jsx_in_try_statements {
            env.validate_no_jsx_in_try_statements = value;
        }
        if let Some(value) = self.validate_no_freezing_known_mutable_functions {
            env.validate_no_freezing_known_mutable_functions = value;
        }
        if let Some(value) = self.validate_no_derived_computations_in_effects {
            env.validate_no_derived_computations_in_effects = value;
        }
        if self.validate_no_capitalized_calls.is_some() {
            env.validate_no_capitalized_calls = self.validate_no_capitalized_calls;
        }
    }
}

/// Decodes the JSON `options` argument. Like `lint::decode_syntax`, this
/// function must not construct a `napi::Error`, so that unit tests can call
/// it.
pub fn decode_lint_options(bytes: &[u8]) -> Result<LintOptions, serde_json::Error> {
    serde_json::from_slice(bytes)
}

#[cfg(test)]
mod tests {
    use super::decode_lint_options;

    #[test]
    fn applies_eslint_plugin_options() {
        let options = decode_lint_options(
            br#"{
                "flowSuppressions": false,
                "environment": {
                    "validateNoSetStateInEffects": true,
                    "validateStaticComponents": true,
                    "validateNoImpureFunctionsInRender": true,
                    "validateNoJSXInTryStatements": true,
                    "validateNoFreezingKnownMutableFunctions": true,
                    "validateNoDerivedComputationsInEffects": true,
                    "validateNoCapitalizedCalls": [],
                    "validateHooksUsage": false
                }
            }"#,
        )
        .expect("valid options")
        .into_plugin_options();
        let env = &options.environment;

        assert!(!options.flow_suppressions);
        assert!(env.validate_no_set_state_in_effects);
        assert!(env.validate_static_components);
        assert!(env.validate_no_impure_functions_in_render);
        assert!(env.validate_no_jsx_in_try_statements);
        assert!(env.validate_no_freezing_known_mutable_functions);
        assert!(env.validate_no_derived_computations_in_effects);
        assert_eq!(env.validate_no_capitalized_calls, Some(vec![]));
        assert!(!env.validate_hooks_usage);
        // Unset options keep the compiler defaults.
        assert!(env.validate_exhaustive_memoization_dependencies);
        assert!(env.enable_function_outlining);
    }

    #[test]
    fn empty_object_keeps_defaults() {
        let options = decode_lint_options(b"{}")
            .expect("valid options")
            .into_plugin_options();

        assert!(options.flow_suppressions);
        assert!(!options.environment.validate_no_set_state_in_effects);
        assert_eq!(options.environment.validate_no_capitalized_calls, None);
    }

    #[test]
    fn rejects_unknown_options() {
        assert!(decode_lint_options(br#"{ "environment": { "unknown": true } }"#).is_err());
        assert!(decode_lint_options(br#"{ "unknown": true }"#).is_err());
    }
}
