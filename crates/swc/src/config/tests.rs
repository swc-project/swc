use swc_config::types::BoolOr;

use crate::{
    config::{Rc, ReactCompilerCompilationMode, ReactCompilerOutputMode, ReactCompilerTarget},
    parse_swcrc,
};

#[test]
fn object() {
    let rc = parse_swcrc(include_str!("object.json")).expect("failed to parse");
    dbg!(&rc);
}

#[test]
fn array() {
    let rc = parse_swcrc(include_str!("array.json")).expect("failed to parse");

    dbg!(&rc);
}

#[test]
fn issue_4390() {
    let rc = parse_swcrc(include_str!("issue-4390.json")).expect("failed to parse");
    dbg!(&rc);
}

#[test]
fn jsonc() {
    let rc = parse_swcrc(include_str!("jsonc.json")).expect("failed to parse");
    dbg!(&rc);
}

#[test]
fn issue_6996() {
    let rc = parse_swcrc(include_str!("issue-6996.json")).expect("failed to parse");
    dbg!(&rc);
}

fn transform_config(json: &str) -> crate::config::TransformConfig {
    match parse_swcrc(json).expect("failed to parse") {
        Rc::Single(config) => config
            .jsc
            .transform
            .into_inner()
            .expect("expected transform config"),
        Rc::Multi(_) => panic!("expected a single config"),
    }
}

#[test]
fn react_compiler_config_bool() {
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": true
                }
            }
        }"#,
    );

    assert!(config.react_compiler.is_true());
}

#[test]
fn react_compiler_config_false() {
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": false
                }
            }
        }"#,
    );

    assert!(config.react_compiler.is_false());
}

#[test]
fn react_compiler_config_object() {
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": {
                        "compilationMode": "all",
                        "target": "18",
                        "outputMode": "lint",
                        "gating": {
                            "source": "shared-runtime",
                            "importSpecifierName": "shouldCompile"
                        }
                    }
                }
            }
        }"#,
    );

    let Some(BoolOr::Data(config)) = config.react_compiler.into_inner() else {
        panic!("expected object config");
    };

    assert!(matches!(
        config.compilation_mode,
        Some(ReactCompilerCompilationMode::All)
    ));
    assert!(matches!(config.target, Some(ReactCompilerTarget::React18)));
    assert!(matches!(
        config.output_mode,
        Some(ReactCompilerOutputMode::Lint)
    ));
    assert_eq!(
        config.gating.as_ref().map(|gating| gating.source.as_str()),
        Some("shared-runtime")
    );
}

#[test]
fn react_compiler_config_environment_enable_function_outlining() {
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": {
                        "environment": {
                            "enableFunctionOutlining": false
                        }
                    }
                }
            }
        }"#,
    );

    let Some(BoolOr::Data(config)) = config.react_compiler.into_inner() else {
        panic!("expected object config");
    };

    assert_eq!(
        config
            .environment
            .and_then(|environment| environment.enable_function_outlining),
        Some(false)
    );
}

#[test]
fn react_compiler_config_environment_validation_flags() {
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": {
                        "eslintSuppressionRules": ["react-hooks/exhaustive-deps"],
                        "environment": {
                            "validateExhaustiveMemoizationDependencies": false,
                            "validateHooksUsage": false
                        }
                    }
                }
            }
        }"#,
    );

    let Some(BoolOr::Data(config)) = config.react_compiler.into_inner() else {
        panic!("expected object config");
    };
    let environment = config.environment.expect("expected environment config");

    assert_eq!(
        environment.validate_exhaustive_memoization_dependencies,
        Some(false)
    );
    assert_eq!(environment.validate_hooks_usage, Some(false));
    assert_eq!(environment.enable_function_outlining, None);
}

#[test]
fn react_compiler_config_environment_eslint_plugin_validation_flags() {
    // The validation options that `eslint-plugin-react-hooks` 7.1.1 sets and
    // that are off by default in the compiler.
    let config = transform_config(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": {
                        "environment": {
                            "validateNoSetStateInEffects": true,
                            "validateStaticComponents": true,
                            "validateNoImpureFunctionsInRender": true,
                            "validateNoJSXInTryStatements": true,
                            "validateNoFreezingKnownMutableFunctions": true,
                            "validateNoDerivedComputationsInEffects": true,
                            "validateNoCapitalizedCalls": []
                        }
                    }
                }
            }
        }"#,
    );

    let Some(BoolOr::Data(config)) = config.react_compiler.into_inner() else {
        panic!("expected object config");
    };
    let environment = config.environment.expect("expected environment config");

    assert_eq!(environment.validate_no_set_state_in_effects, Some(true));
    assert_eq!(environment.validate_static_components, Some(true));
    assert_eq!(
        environment.validate_no_impure_functions_in_render,
        Some(true)
    );
    assert_eq!(environment.validate_no_jsx_in_try_statements, Some(true));
    assert_eq!(
        environment.validate_no_freezing_known_mutable_functions,
        Some(true)
    );
    assert_eq!(
        environment.validate_no_derived_computations_in_effects,
        Some(true)
    );
    assert_eq!(environment.validate_no_capitalized_calls, Some(vec![]));
    assert_eq!(environment.validate_hooks_usage, None);

    #[cfg(feature = "react-compiler")]
    {
        let mut options = swc_ecma_react_compiler::default_plugin_options();
        environment.apply_to(&mut options);
        let environment = &options.environment;

        assert!(environment.validate_no_set_state_in_effects);
        assert!(environment.validate_static_components);
        assert!(environment.validate_no_impure_functions_in_render);
        assert!(environment.validate_no_jsx_in_try_statements);
        assert!(environment.validate_no_freezing_known_mutable_functions);
        assert!(environment.validate_no_derived_computations_in_effects);
        assert_eq!(environment.validate_no_capitalized_calls, Some(vec![]));
        // Unset options keep the compiler defaults.
        assert!(environment.validate_hooks_usage);
        assert!(environment.enable_function_outlining);
    }
}

#[test]
fn react_compiler_config_environment_rejects_camel_case_jsx_name() {
    // Babel spells this option `validateNoJSXInTryStatements`; only that
    // spelling is accepted.
    let result = parse_swcrc(
        r#"{
            "jsc": {
                "transform": {
                    "reactCompiler": {
                        "environment": { "validateNoJsxInTryStatements": true }
                    }
                }
            }
        }"#,
    );

    assert!(result.is_err());
}
