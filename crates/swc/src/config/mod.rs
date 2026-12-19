use std::{
    collections::HashMap,
    env,
    path::{Path, PathBuf},
    sync::Arc,
};

#[cfg(any(
    feature = "module",
    all(feature = "plugin", not(target_arch = "wasm32"))
))]
use anyhow::Context;
use anyhow::{bail, Error};
use bytes_str::BytesStr;
use dashmap::DashMap;
use either::Either;
use indexmap::IndexMap;
use once_cell::sync::Lazy;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use swc_atoms::Atom;
#[allow(unused)]
use swc_common::plugin::metadata::TransformPluginMetadataContext;
use swc_common::{
    comments::{Comments, SingleThreadedComments},
    errors::Handler,
    FileName, Mark, SourceMap,
};
#[cfg(feature = "react-compiler")]
use swc_common::{BytePos, Span, Spanned};
pub use swc_compiler_base::SourceMapsConfig;
pub use swc_config::is_module::IsModule;
use swc_config::{
    file_pattern::FilePattern,
    merge::Merge,
    types::{BoolConfig, BoolOr, BoolOrDataConfig, MergingOption},
};
use swc_ecma_ast::{noop_pass, EsVersion, Expr, Pass, Program};
use swc_ecma_ext_transforms::jest;
#[cfg(feature = "lint")]
use swc_ecma_lints::{
    config::LintConfig,
    rules::{lint_pass, LintParams},
};
#[cfg(feature = "module")]
use swc_ecma_loader::resolvers::{
    lru::CachingResolver, node::NodeModulesResolver, tsc::TsConfigResolver,
};
pub use swc_ecma_minifier::js::*;
use swc_ecma_minifier::option::terser::TerserTopLevelOptions;
use swc_ecma_parser::{parse_file_as_expr, Syntax, TsSyntax};
use swc_ecma_preset_env::{Caniuse, Feature};
pub use swc_ecma_transforms::proposals::DecoratorVersion;
use swc_ecma_transforms::{
    fixer::{fixer, paren_remover},
    helpers,
    hygiene::{self, hygiene_with_config},
    optimization::{const_modules, json_parse, simplifier},
    proposals::{
        decorators, explicit_resource_management::explicit_resource_management,
        export_default_from, import_attributes,
    },
    react::{self, default_pragma, default_pragma_frag},
    resolver,
    typescript::{self, TsImportExportAssignConfig},
    Assumptions,
};
use swc_ecma_transforms_compat::es2015::regenerator;
#[cfg(feature = "module")]
use swc_ecma_transforms_module::{
    self as modules,
    path::{ImportResolver, NodeImportResolver, Resolver},
    rewriter::import_rewriter,
    util, EsModuleConfig,
};
use swc_ecma_transforms_optimization::{
    inline_globals,
    simplify::{dce::Config as DceConfig, Config as SimplifyConfig},
    GlobalExprMap,
};
use swc_ecma_utils::{drop_span, NodeIgnoringSpan};
use swc_ecma_visit::VisitMutWith;
use swc_visit::Optional;

pub use crate::plugin::PluginConfig;
#[cfg(feature = "module")]
use crate::SwcImportResolver;
use crate::{builder::MinifierPass, dropped_comments_preserver::dropped_comments_preserver};

#[cfg(test)]
mod tests;

#[cfg(feature = "plugin")]
/// A shared instance to plugin's module bytecode cache.
pub static PLUGIN_MODULE_CACHE: Lazy<swc_plugin_runner::cache::PluginModuleCache> =
    Lazy::new(Default::default);

/// Create a new cache instance if not initialized. This can be called multiple
/// time, but any subsequent call will be ignored.
///
/// This fn have a side effect to create path to cache if given path is not
/// resolvable if fs_cache_store is enabled. If root is not specified, it'll
/// generate default root for cache location.
///
/// If cache failed to initialize filesystem cache for given location
/// it'll be serve in-memory cache only.
#[cfg(feature = "plugin")]
pub fn init_plugin_module_cache_once(
    enable_fs_cache_store: bool,
    fs_cache_store_root: Option<&str>,
) {
    PLUGIN_MODULE_CACHE.inner.get_or_init(|| {
        parking_lot::Mutex::new(swc_plugin_runner::cache::PluginModuleCache::create_inner(
            enable_fs_cache_store,
            fs_cache_store_root,
        ))
    });
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseOptions {
    #[serde(default)]
    pub comments: bool,
    #[serde(flatten)]
    pub syntax: Syntax,

    #[serde(default)]
    pub is_module: IsModule,

    #[serde(default)]
    pub target: EsVersion,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Options {
    #[serde(flatten)]
    pub config: Config,

    #[serde(skip_deserializing, default)]
    pub skip_helper_injection: bool,

    #[serde(skip_deserializing, default)]
    pub disable_hygiene: bool,

    #[serde(skip_deserializing, default)]
    pub disable_fixer: bool,

    #[serde(skip_deserializing, default)]
    pub top_level_mark: Option<Mark>,

    #[serde(skip_deserializing, default)]
    pub unresolved_mark: Option<Mark>,

    #[cfg(not(all(target_arch = "wasm32", not(target_os = "wasi"))))]
    #[serde(default = "default_cwd")]
    pub cwd: PathBuf,

    #[serde(default)]
    pub caller: Option<CallerOptions>,

    #[serde(default)]
    pub filename: String,

    #[serde(default)]
    pub config_file: Option<ConfigFile>,

    #[serde(default)]
    pub root: Option<PathBuf>,

    #[serde(default)]
    pub root_mode: RootMode,

    #[serde(default = "default_swcrc")]
    pub swcrc: bool,

    #[cfg(not(all(target_arch = "wasm32", not(target_os = "wasi"))))]
    #[serde(default)]
    pub swcrc_roots: Option<PathBuf>,

    #[serde(default = "default_env_name")]
    pub env_name: String,

    #[serde(default)]
    pub source_maps: Option<SourceMapsConfig>,

    #[serde(default)]
    pub source_file_name: Option<String>,

    #[serde(default)]
    pub source_root: Option<String>,

    #[serde(default)]
    pub output_path: Option<PathBuf>,

    #[serde(default)]
    pub experimental: ExperimentalOptions,

    #[serde(skip, default)]
    pub runtime_options: RuntimeOptions,
}

#[derive(Clone, Debug)]
pub struct RuntimeOptions {
    #[cfg(feature = "plugin")]
    pub(crate) plugin_runtime: Option<Arc<dyn swc_plugin_runner::runtime::Runtime>>,
}

impl RuntimeOptions {
    #[cfg(feature = "plugin")]
    pub fn plugin_runtime(
        mut self,
        plugin_runtime: Arc<dyn swc_plugin_runner::runtime::Runtime>,
    ) -> Self {
        self.plugin_runtime = Some(plugin_runtime);
        self
    }
}

#[allow(clippy::derivable_impls)]
impl Default for RuntimeOptions {
    fn default() -> Self {
        RuntimeOptions {
            #[cfg(all(feature = "plugin", feature = "plugin_backend_wasmer"))]
            plugin_runtime: Some(Arc::new(swc_plugin_backend_wasmer::WasmerRuntime)),
            #[cfg(all(feature = "plugin", not(feature = "plugin_backend_wasmer")))]
            plugin_runtime: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExperimentalOptions {
    #[serde(default)]
    pub error_format: Option<ErrorFormat>,
}

impl Options {
    pub fn codegen_target(&self) -> Option<EsVersion> {
        self.config.jsc.target
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputSourceMap {
    Bool(bool),
    Str(String),
}

impl Default for InputSourceMap {
    fn default() -> Self {
        InputSourceMap::Bool(true)
    }
}

impl Options {
    /// `parse`: `(syntax, target, is_module)`
    ///
    /// `parse` should use `comments`.
    #[allow(clippy::too_many_arguments)]
    pub fn build_as_input<'a, P>(
        &self,
        cm: &Arc<SourceMap>,
        base: &FileName,
        parse: impl FnOnce(Syntax, EsVersion, IsModule) -> Result<(Program, bool), Error>,
        output_path: Option<&Path>,
        source_root: Option<String>,
        source_file_name: Option<String>,
        source_map_ignore_list: Option<FilePattern>,

        handler: &Handler,
        config: Option<Config>,
        comments: Option<&'a SingleThreadedComments>,
        custom_before_pass: impl FnOnce(&Program) -> P,
    ) -> Result<BuiltInput<Box<dyn 'a + Pass>>, Error>
    where
        P: 'a + Pass,
    {
        let mut cfg = self.config.clone();

        cfg.merge(config.unwrap_or_default());

        let base_dir = self.root.clone().unwrap_or_else(|| {
            #[cfg(not(all(target_arch = "wasm32", not(target_os = "wasi"))))]
            {
                self.cwd.clone()
            }
            #[cfg(all(target_arch = "wasm32", not(target_os = "wasi")))]
            {
                PathBuf::new()
            }
        });

        #[cfg(all(
            feature = "module",
            not(all(target_arch = "wasm32", not(target_os = "wasi")))
        ))]
        if let Some(crate::config::ModuleConfig::Amd(amd)) = &mut cfg.module {
            if let Some(root) = &amd.module_root {
                let root_path = Path::new(root);
                if root_path.is_relative() {
                    let joined = base_dir.join(root_path);
                    amd.module_root = Some(joined.to_string_lossy().to_string());
                }
            }
        }

        if let FileName::Real(base) = base {
            cfg.adjust(base);
        }

        let is_module = cfg.is_module.unwrap_or_default();

        let mut source_maps = self.source_maps.clone();
        source_maps.merge(cfg.source_maps.clone());

        let JscConfig {
            assumptions,
            transform,
            syntax,
            external_helpers,
            target,
            loose,
            keep_class_names,
            base_url,
            paths,
            minify: mut js_minify,
            experimental,
            #[cfg(feature = "lint")]
            lints,
            preserve_all_comments,
            rewrite_relative_import_extensions,
            preserve_symlinks,
            ..
        } = cfg.jsc;
        let loose = loose.into_bool();
        let preserve_all_comments = preserve_all_comments.into_bool();
        let preserve_symlinks = preserve_symlinks.into_bool();
        let keep_class_names = keep_class_names.into_bool();
        let external_helpers = external_helpers.into_bool();

        // Module lowering historically kept its default semantics with
        // `jsc.loose`.
        #[cfg(feature = "module")]
        let module_assumptions = assumptions.unwrap_or_default();

        let mut assumptions = assumptions.unwrap_or_else(|| {
            if loose {
                Assumptions::all()
            } else {
                Assumptions::default()
            }
        });

        let unresolved_mark = self.unresolved_mark.unwrap_or_default();
        let top_level_mark = self.top_level_mark.unwrap_or_default();

        if target.is_some() && cfg.env.is_some() {
            bail!("`env` and `jsc.target` cannot be used together");
        }

        let es_version = target.unwrap_or_default();

        let syntax = syntax.unwrap_or_default();

        let (mut program, flow_strip_script_like_module) = parse(syntax, es_version, is_module)?;

        let mut transform = transform.into_inner().unwrap_or_default();

        #[cfg(feature = "react-compiler")]
        if let Some(options) = react_compiler_options(transform.react_compiler.clone(), base) {
            let fm = if program.span().is_dummy() {
                cm.get_source_file(base)
            } else {
                cm.try_lookup_byte_offset(program.span().lo)
                    .ok()
                    .map(|source| source.sf)
            };

            if let Some(fm) = fm {
                let source_type = swc_ecma_react_compiler::SourceType::from_program(&program)
                    .with_typescript(syntax.typescript());
                let result = swc_ecma_react_compiler::transform(
                    &program,
                    source_type,
                    &fm.src,
                    comments,
                    options,
                );
                emit_react_compiler_diagnostics(handler, &result.diagnostics);

                if let Some(compiled) = result.program {
                    program = compiled;
                }
            } else {
                handler
                    .struct_warn("React Compiler is enabled, but the source text is unavailable")
                    .emit();
            }
        }

        #[cfg(not(feature = "react-compiler"))]
        if transform.react_compiler.is_true() || transform.react_compiler.is_obj() {
            handler
                .struct_warn(
                    "React Compiler is configured, but swc was built without the `react-compiler` \
                     feature",
                )
                .emit();
        }

        // Do a resolver pass before everything.
        //
        // We do this before creating custom passes, so custom passses can use
        // the variable management system based on the syntax contexts.
        if syntax.typescript() {
            assumptions.set_class_methods |= !transform.use_define_for_class_fields.into_bool();
        }

        assumptions.set_public_class_fields |= !transform.use_define_for_class_fields.into_bool();

        program.visit_mut_with(&mut resolver(
            unresolved_mark,
            top_level_mark,
            syntax.typescript(),
        ));

        let default_top_level = program.is_module() && !flow_strip_script_like_module;

        js_minify = js_minify.map(|mut c| {
            let compress = c
                .compress
                .unwrap_as_option(|default| match default {
                    Some(true) => Some(Default::default()),
                    _ => None,
                })
                .map(|mut c| {
                    if c.toplevel.is_none() {
                        c.toplevel = Some(TerserTopLevelOptions::Bool(default_top_level));
                    }

                    if matches!(
                        cfg.module,
                        None | Some(ModuleConfig::Es6(..) | ModuleConfig::NodeNext(..))
                    ) {
                        c.module = true;
                    }

                    c
                })
                .map(BoolOrDataConfig::from_obj)
                .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));

            let mangle = c
                .mangle
                .unwrap_as_option(|default| match default {
                    Some(true) => Some(Default::default()),
                    _ => None,
                })
                .map(|mut c| {
                    if c.top_level.is_none() {
                        c.top_level = Some(default_top_level);
                    }

                    c
                })
                .map(BoolOrDataConfig::from_obj)
                .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));

            if c.toplevel.is_none() {
                c.toplevel = Some(default_top_level);
            }

            JsMinifyOptions {
                compress,
                mangle,
                ..c
            }
        });

        if js_minify.is_some() && js_minify.as_ref().unwrap().keep_fnames {
            js_minify = js_minify.map(|c| {
                let compress = c
                    .compress
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    })
                    .map(|mut c| {
                        c.keep_fnames = true;
                        c
                    })
                    .map(BoolOrDataConfig::from_obj)
                    .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));
                let mangle = c
                    .mangle
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    })
                    .map(|mut c| {
                        c.keep_fn_names = true;
                        c
                    })
                    .map(BoolOrDataConfig::from_obj)
                    .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));
                JsMinifyOptions {
                    compress,
                    mangle,
                    ..c
                }
            });
        }

        if js_minify.is_some() && js_minify.as_ref().unwrap().keep_classnames {
            js_minify = js_minify.map(|c| {
                let compress = c
                    .compress
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    })
                    .map(|mut c| {
                        c.keep_classnames = true;
                        c
                    })
                    .map(BoolOrDataConfig::from_obj)
                    .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));
                let mangle = c
                    .mangle
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    })
                    .map(|mut c| {
                        c.keep_class_names = true;
                        c
                    })
                    .map(BoolOrDataConfig::from_obj)
                    .unwrap_or_else(|| BoolOrDataConfig::from_bool(false));
                JsMinifyOptions {
                    compress,
                    mangle,
                    ..c
                }
            });
        }

        let preserve_comments = if preserve_all_comments {
            BoolOr::Bool(true)
        } else {
            js_minify
                .as_ref()
                .map(|v| match v.format.comments.clone().into_inner() {
                    Some(v) => v,
                    None => BoolOr::Bool(true),
                })
                .unwrap_or_else(|| {
                    BoolOr::Data(if cfg.minify.into_bool() {
                        JsMinifyCommentOption::PreserveSomeComments
                    } else {
                        JsMinifyCommentOption::PreserveAllComments
                    })
                })
        };

        if syntax.typescript() {
            transform.legacy_decorator = true.into();
        }
        let optimizer = transform.optimizer;

        let const_modules = {
            let enabled = transform.const_modules.is_some();
            let config = transform.const_modules.unwrap_or_default();

            let globals = config.globals;
            Optional::new(const_modules(cm.clone(), globals), enabled)
        };

        let json_parse_pass = {
            optimizer
                .as_ref()
                .and_then(|v| v.jsonify)
                .as_ref()
                .map(|cfg| json_parse(cfg.min_cost))
        };

        let simplifier_pass = {
            if let Some(ref opts) = optimizer.as_ref().and_then(|o| o.simplify) {
                match opts {
                    SimplifyOption::Bool(allow_simplify) => {
                        if *allow_simplify {
                            Some(simplifier(unresolved_mark, Default::default()))
                        } else {
                            None
                        }
                    }
                    SimplifyOption::Json(cfg) => Some(simplifier(
                        unresolved_mark,
                        SimplifyConfig {
                            dce: DceConfig {
                                preserve_imports_with_side_effects: cfg
                                    .preserve_imports_with_side_effects,
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                    )),
                }
            } else {
                None
            }
        };

        let optimization = {
            optimizer
                .and_then(|o| o.globals)
                .map(|opts| opts.build(cm, handler))
        };

        let pass = (
            const_modules,
            optimization,
            Optional::new(export_default_from(), syntax.export_default_from()),
            simplifier_pass,
            json_parse_pass,
        );

        let import_export_assign_config = match cfg.module {
            Some(ModuleConfig::Es6(..)) => TsImportExportAssignConfig::EsNext,
            Some(ModuleConfig::CommonJs(..))
            | Some(ModuleConfig::Amd(..))
            | Some(ModuleConfig::Umd(..))
            | Some(ModuleConfig::SystemJs(..)) => TsImportExportAssignConfig::Preserve,
            Some(ModuleConfig::NodeNext(..)) => TsImportExportAssignConfig::NodeNext,
            _ => TsImportExportAssignConfig::Classic,
        };

        let verbatim_module_syntax = transform.verbatim_module_syntax.into_bool();
        let ts_enum_is_mutable = transform.ts_enum_is_mutable.into_bool();

        let charset = cfg.jsc.output.charset.or_else(|| {
            if js_minify.as_ref()?.format.ascii_only {
                Some(OutputCharset::Ascii)
            } else {
                None
            }
        });

        // inline_script defaults to true, but it's case only if minify is
        // enabled. This is because minifier API is compatible with Terser, and
        // Terser defaults to true, while by default swc itself doesn't enable
        // inline_script by default.
        let codegen_inline_script = js_minify.as_ref().is_some_and(|v| v.format.inline_script);

        let preamble = if !cfg.jsc.output.preamble.is_empty() {
            cfg.jsc.output.preamble
        } else {
            js_minify
                .as_ref()
                .map(|v| v.format.preamble.clone())
                .unwrap_or_default()
        };

        let paths = paths.into_iter().collect();
        let resolver = ModuleConfig::get_resolver(
            &base_url,
            paths,
            base,
            cfg.module.as_ref(),
            preserve_symlinks,
            &base_dir,
        );

        let target = es_version;
        let inject_helpers = !self.skip_helper_injection;
        let fixer_enabled = !self.disable_fixer;
        let hygiene_config = if self.disable_hygiene {
            None
        } else {
            Some(hygiene::Config {
                keep_class_names,
                ..hygiene::Config::hygiene_default()
            })
        };
        let env = cfg.env.map(Into::into);

        // Implementing finalize logic directly
        #[cfg(feature = "module")]
        let (need_analyzer, import_interop, ignore_dynamic) = match cfg.module {
            Some(ModuleConfig::CommonJs(ref c)) => (true, c.import_interop(), c.ignore_dynamic),
            Some(ModuleConfig::Amd(ref c)) => {
                (true, c.config.import_interop(), c.config.ignore_dynamic)
            }
            Some(ModuleConfig::Umd(ref c)) => {
                (true, c.config.import_interop(), c.config.ignore_dynamic)
            }
            Some(ModuleConfig::SystemJs(_))
            | Some(ModuleConfig::Es6(..))
            | Some(ModuleConfig::NodeNext(..))
            | None => (false, true.into(), true),
        };

        let feature_config = env
            .as_ref()
            .map(|e: &swc_ecma_preset_env::EnvConfig| e.get_feature_config());

        // compat
        let compat_pass = {
            if let Some(env_config) = env {
                Either::Left(swc_ecma_preset_env::transform_from_env(
                    unresolved_mark,
                    comments.map(|v| v as &dyn Comments),
                    env_config,
                    assumptions,
                ))
            } else {
                Either::Right(swc_ecma_preset_env::transform_from_es_version(
                    unresolved_mark,
                    comments.map(|v| v as &dyn Comments),
                    target,
                    assumptions,
                    loose,
                ))
            }
        };

        let is_mangler_enabled = js_minify
            .as_ref()
            .map(|v| v.mangle.is_obj() || v.mangle.is_true())
            .unwrap_or(false);

        let jsx_preserve = transform.react.runtime == Some(react::Runtime::Preserve);

        #[cfg(feature = "module")]
        let rewrite_import_pass: Box<dyn Pass> = {
            let swc_import_rewriter: Box<dyn Pass> = match resolver.clone() {
                Some((base, resolver)) => match cfg.module {
                    None | Some(ModuleConfig::Es6(..)) | Some(ModuleConfig::NodeNext(..)) => {
                        Box::new(import_rewriter(base, resolver))
                    }
                    _ => Box::new(noop_pass()),
                },
                None => Box::new(noop_pass()),
            };

            let typescript_import_rewriter = Optional::new(
                modules::rewriter::typescript_import_rewriter(jsx_preserve),
                rewrite_relative_import_extensions.into_bool(),
            );

            // swc_import_rewriter should be in front of
            // typescript_import_rewriter because path aliases should be
            // resolved before rewriting relative import extensions
            Box::new((swc_import_rewriter, typescript_import_rewriter))
        };
        #[cfg(not(feature = "module"))]
        let rewrite_import_pass: Box<dyn Pass> = {
            let _ = &resolver;
            let _ = &cfg.module;
            let _ = rewrite_relative_import_extensions;
            Box::new(noop_pass())
        };

        #[cfg(feature = "module")]
        let module_pass: Box<dyn Pass> = Box::new((
            // module / helper
            Optional::new(
                modules::import_analysis::import_analyzer_with_assumptions(
                    import_interop,
                    ignore_dynamic,
                    module_assumptions,
                ),
                need_analyzer,
            ),
            // Rewrite import pass should be before inject_helpers pass because
            // typescript import rewriter may require
            // ts_rewrite_relative_import_extension helper
            rewrite_import_pass,
            Optional::new(helpers::inject_helpers(unresolved_mark), inject_helpers),
            ModuleConfig::build_with_assumptions(
                cm.clone(),
                comments.map(|v| v as &dyn Comments),
                cfg.module,
                unresolved_mark,
                resolver.clone(),
                module_assumptions,
                |f| {
                    feature_config
                        .as_ref()
                        .map_or_else(|| target.caniuse(f), |env| env.caniuse(f))
                },
            ),
        ));
        #[cfg(not(feature = "module"))]
        let module_pass: Box<dyn Pass> = {
            let _ = &cfg.module;
            let _ = &resolver;
            let _ = &feature_config;
            Box::new((
                rewrite_import_pass,
                Optional::new(helpers::inject_helpers(unresolved_mark), inject_helpers),
                ModuleConfig::build(
                    cm.clone(),
                    comments.map(|v| v as &dyn Comments),
                    cfg.module,
                    unresolved_mark,
                    |_f| true,
                ),
            ))
        };

        let built_pass = (
            pass,
            Optional::new(
                paren_remover(comments.map(|v| v as &dyn Comments)),
                fixer_enabled,
            ),
            compat_pass,
            module_pass,
            MinifierPass {
                options: js_minify,
                cm: cm.clone(),
                comments: comments.map(|v| v as &dyn Comments),
                top_level_mark,
            },
            Optional::new(
                hygiene_with_config(swc_ecma_transforms_base::hygiene::Config {
                    top_level_mark,
                    ..hygiene_config
                        .clone()
                        .unwrap_or_else(hygiene::Config::hygiene_default)
                }),
                hygiene_config.is_some() && !is_mangler_enabled,
            ),
            Optional::new(fixer(comments.map(|v| v as &dyn Comments)), fixer_enabled),
        );

        let keep_import_attributes = experimental.keep_import_attributes.into_bool();

        #[cfg(feature = "plugin")]
        let plugin_transforms: Box<dyn Pass> = {
            let transform_filename = match base {
                FileName::Real(path) => path.as_os_str().to_str().map(String::from),
                FileName::Custom(filename) => Some(filename.to_owned()),
                _ => None,
            };
            let transform_metadata_context = Arc::new(TransformPluginMetadataContext::new(
                transform_filename,
                self.env_name.to_owned(),
                None,
            ));

            // Embedded runtime plugin target, based on assumption we have
            // 1. filesystem access for the cache
            // 2. embedded runtime can compiles & execute wasm
            #[cfg(all(feature = "plugin", not(target_arch = "wasm32")))]
            {
                let plugin_runtime = self
                    .runtime_options
                    .plugin_runtime
                    .clone()
                    .context("plugin runtime not configured")?;

                if let Some(plugins) = &experimental.plugins {
                    crate::plugin::compile_wasm_plugins(
                        experimental.cache_root.as_deref(),
                        plugins,
                        &*plugin_runtime,
                    )
                    .context("Failed to compile wasm plugins")?;
                }

                Box::new(crate::plugin::plugins(
                    experimental.plugins,
                    experimental.plugin_env_vars,
                    transform_metadata_context,
                    comments.cloned(),
                    cm.clone(),
                    unresolved_mark,
                    plugin_runtime,
                ))
            }

            // Native runtime plugin target, based on assumption we have
            // 1. no filesystem access, loading binary / cache management should
            //    be
            // performed externally
            // 2. native runtime compiles & execute wasm (i.e v8 on node,
            //    chrome)
            #[cfg(all(feature = "plugin", target_arch = "wasm32"))]
            {
                handler.warn(
                    "Currently @swc/wasm does not support plugins, plugin transform will be \
                     skipped. Refer https://github.com/swc-project/swc/issues/3934 for the details.",
                );

                Box::new(noop_pass())
            }
        };

        #[cfg(not(feature = "plugin"))]
        let plugin_transforms: Box<dyn Pass> = {
            if experimental.plugins.is_some() {
                handler.warn(
                    "Plugin is not supported with current @swc/core. Plugin transform will be \
                     skipped.",
                );
            }
            Box::new(noop_pass())
        };

        let mut plugin_transforms = Some(plugin_transforms);

        let pass: Box<dyn Pass> = if experimental
            .disable_builtin_transforms_for_internal_testing
            .into_bool()
        {
            plugin_transforms.unwrap()
        } else {
            let jsx_enabled = syntax.jsx() && !jsx_preserve;

            let decorator_pass: Box<dyn Pass> =
                match transform.decorator_version.unwrap_or_default() {
                    DecoratorVersion::V202112 => Box::new(decorators(decorators::Config {
                        legacy: transform.legacy_decorator.into_bool(),
                        emit_metadata: transform.decorator_metadata.into_bool(),
                        use_define_for_class_fields: !assumptions.set_public_class_fields,
                    })),
                    DecoratorVersion::V202203 => Box::new(
                        swc_ecma_transforms::proposals::decorator_2022_03::decorator_2022_03(),
                    ),
                    DecoratorVersion::V202311 => Box::new(
                        swc_ecma_transforms::proposals::decorator_2023_11::decorator_2023_11(),
                    ),
                };
            #[cfg(feature = "lint")]
            let lint = {
                use swc_common::SyntaxContext;
                let disable_all_lints = experimental.disable_all_lints.into_bool();
                let unresolved_ctxt = SyntaxContext::empty().apply_mark(unresolved_mark);
                let top_level_ctxt = SyntaxContext::empty().apply_mark(top_level_mark);
                Optional::new(
                    lint_pass(swc_ecma_lints::rules::all(LintParams {
                        program: &program,
                        lint_config: &lints,
                        top_level_ctxt,
                        unresolved_ctxt,
                        es_version,
                        source_map: cm.clone(),
                    })),
                    !disable_all_lints,
                )
            };
            Box::new((
                (
                    if experimental.run_plugin_first.into_bool() {
                        plugin_transforms.take()
                    } else {
                        None
                    },
                    #[cfg(feature = "lint")]
                    lint,
                    // Decorators may use type information
                    Optional::new(decorator_pass, syntax.decorators()),
                    // The transform strips import assertions, so it's only
                    // enabled if keep_import_assertions is false.
                    Optional::new(import_attributes(), !keep_import_attributes),
                ),
                ({
                    let native_class_properties = !assumptions.set_public_class_fields
                        && feature_config.as_ref().map_or_else(
                            || target.caniuse(Feature::ClassProperties),
                            |env| env.caniuse(Feature::ClassProperties),
                        );

                    let ts_config = typescript::Config {
                        import_export_assign_config,
                        verbatim_module_syntax,
                        native_class_properties,
                        ts_enum_is_mutable,
                        flow_syntax: syntax.flow(),
                        ..Default::default()
                    };

                    (
                        Optional::new(
                            typescript::typescript(ts_config, unresolved_mark, top_level_mark),
                            syntax.typescript() && !jsx_enabled,
                        ),
                        Optional::new(
                            typescript::tsx::<Option<&dyn Comments>>(
                                cm.clone(),
                                ts_config,
                                typescript::TsxConfig {
                                    pragma: Some(
                                        transform
                                            .react
                                            .pragma
                                            .clone()
                                            .unwrap_or_else(default_pragma),
                                    ),
                                    pragma_frag: Some(
                                        transform
                                            .react
                                            .pragma_frag
                                            .clone()
                                            .unwrap_or_else(default_pragma_frag),
                                    ),
                                },
                                comments.map(|v| v as _),
                                unresolved_mark,
                                top_level_mark,
                            ),
                            syntax.typescript() && jsx_enabled,
                        ),
                    )
                }),
                // `using` declarations are lowered after TypeScript lowers its runtime
                // declarations (`enum`, `namespace`, `declare`), so that the transform
                // does not get these TypeScript-only module items.
                //
                // `import x = require("y")` can still reach the transform: the
                // TypeScript transform keeps it for the CommonJS, AMD, UMD, and
                // SystemJS module transforms.
                Optional::new(
                    explicit_resource_management(),
                    syntax.explicit_resource_management(),
                ),
                (
                    plugin_transforms.take(),
                    custom_before_pass(&program),
                    // handle jsx
                    Optional::new(
                        react::react::<&dyn Comments>(
                            cm.clone(),
                            comments.map(|v| v as _),
                            transform.react,
                            top_level_mark,
                            unresolved_mark,
                        ),
                        jsx_enabled,
                    ),
                    built_pass,
                    Optional::new(jest::jest(), transform.hidden.jest.into_bool()),
                    Optional::new(
                        dropped_comments_preserver(comments.cloned()),
                        preserve_all_comments,
                    ),
                ),
            ))
        };

        Ok(BuiltInput {
            program,
            minify: cfg.minify.into_bool(),
            pass,
            external_helpers,
            syntax,
            target: es_version,
            is_module,
            source_maps: source_maps.unwrap_or(SourceMapsConfig::Bool(false)),
            inline_sources_content: cfg.inline_sources_content.into_bool(),
            input_source_map: cfg.input_source_map.clone().unwrap_or_default(),
            output_path: output_path.map(|v| v.to_path_buf()),
            source_root,
            source_file_name,
            source_map_ignore_list,
            comments: comments.cloned(),
            preserve_comments,
            emit_source_map_columns: cfg.emit_source_map_columns.into_bool(),
            output: JscOutputConfig {
                charset,
                preamble,
                ..cfg.jsc.output
            },
            emit_assert_for_import_attributes: experimental
                .emit_assert_for_import_attributes
                .into_bool(),
            emit_source_map_scopes: experimental.emit_source_map_scopes.into_bool(),
            codegen_inline_script,
            flow_strip_script_like_module,
            emit_isolated_dts: experimental.emit_isolated_dts.into_bool(),
            unresolved_mark,
            #[cfg(feature = "module")]
            resolver,
        })
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum RootMode {
    #[default]
    #[serde(rename = "root")]
    Root,
    #[serde(rename = "upward")]
    Upward,
    #[serde(rename = "upward-optional")]
    UpwardOptional,
}

pub const fn default_swcrc() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConfigFile {
    Bool(bool),
    Str(String),
}

impl Default for ConfigFile {
    fn default() -> Self {
        ConfigFile::Bool(true)
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallerOptions {
    pub name: String,
}

#[cfg(not(all(target_arch = "wasm32", not(target_os = "wasi"))))]
fn default_cwd() -> PathBuf {
    static CWD: Lazy<PathBuf> = Lazy::new(|| ::std::env::current_dir().unwrap());

    CWD.clone()
}

/// `.swcrc` file
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, rename = "swcrc")]
#[allow(clippy::large_enum_variant)]
pub enum Rc {
    Single(Config),
    Multi(Vec<Config>),
}

impl Default for Rc {
    fn default() -> Self {
        Rc::Multi(vec![
            Config {
                env: None,
                test: None,
                exclude: Some(FileMatcher::Pattern(FilePattern::Regex("\\.tsx?$".into()))),
                jsc: JscConfig {
                    syntax: Some(Default::default()),
                    ..Default::default()
                },
                ..Default::default()
            },
            Config {
                env: None,
                test: Some(FileMatcher::Pattern(FilePattern::Regex("\\.tsx$".into()))),
                exclude: None,
                jsc: JscConfig {
                    syntax: Some(Syntax::Typescript(TsSyntax {
                        tsx: true,
                        ..Default::default()
                    })),
                    ..Default::default()
                },
                ..Default::default()
            },
            Config {
                env: None,
                test: Some(FileMatcher::Pattern(FilePattern::Regex(
                    "\\.(cts|mts)$".into(),
                ))),
                exclude: None,
                jsc: JscConfig {
                    syntax: Some(Syntax::Typescript(TsSyntax {
                        tsx: false,
                        disallow_ambiguous_jsx_like: true,
                        ..Default::default()
                    })),
                    ..Default::default()
                },
                ..Default::default()
            },
            Config {
                env: None,
                test: Some(FileMatcher::Pattern(FilePattern::Regex("\\.ts$".into()))),
                exclude: None,
                jsc: JscConfig {
                    syntax: Some(Syntax::Typescript(TsSyntax {
                        tsx: false,
                        ..Default::default()
                    })),
                    ..Default::default()
                },
                ..Default::default()
            },
        ])
    }
}

impl Rc {
    /// This method returns `Ok(None)` if the file should be ignored.
    pub fn into_config(self, filename: Option<&Path>) -> Result<Option<Config>, Error> {
        let cs = match self {
            Rc::Single(mut c) => match filename {
                Some(filename) => {
                    if c.matches(filename)? {
                        c.adjust(filename);

                        return Ok(Some(c));
                    } else {
                        return Ok(None);
                    }
                }
                // TODO
                None => return Ok(Some(c)),
            },
            Rc::Multi(cs) => cs,
        };

        match filename {
            Some(filename) => {
                for mut c in cs {
                    if c.matches(filename)? {
                        c.adjust(filename);

                        return Ok(Some(c));
                    }
                }
            }
            None => return Ok(Some(Config::default())),
        }

        bail!(".swcrc exists but not matched")
    }
}

/// A single object in the `.swcrc` file
#[derive(Debug, Default, Clone, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub env: Option<swc_ecma_preset_env::Config>,

    #[serde(default)]
    pub test: Option<FileMatcher>,

    #[serde(default)]
    pub exclude: Option<FileMatcher>,

    #[serde(default)]
    pub jsc: JscConfig,

    #[serde(default)]
    pub module: Option<ModuleConfig>,

    #[serde(default)]
    pub minify: BoolConfig<false>,

    #[serde(default)]
    pub input_source_map: Option<InputSourceMap>,

    /// Possible values are: `'inline'`, `true`, `false`.
    #[serde(default)]
    pub source_maps: Option<SourceMapsConfig>,

    #[serde(default)]
    pub source_map_ignore_list: Option<FilePattern>,

    #[serde(default)]
    pub inline_sources_content: BoolConfig<true>,

    #[serde(default)]
    pub emit_source_map_columns: BoolConfig<true>,

    #[serde(default)]
    pub error: ErrorConfig,

    #[serde(default)]
    pub is_module: Option<IsModule>,

    #[serde(rename = "$schema")]
    pub schema: Option<String>,
}

impl Config {
    /// Adjust config for `file`.
    ///
    ///
    ///
    /// - typescript: `tsx` will be modified if file extension is `ts`.
    pub fn adjust(&mut self, file: &Path) {
        if let Some(Syntax::Typescript(TsSyntax { tsx, dts, .. })) = &mut self.jsc.syntax {
            let is_dts = file
                .file_name()
                .and_then(|f| f.to_str())
                .map(|s| s.ends_with(".d.ts"))
                .unwrap_or(false);

            if is_dts {
                *dts = true;
            }

            if file.extension() == Some("tsx".as_ref()) {
                *tsx = true;
            } else if file.extension() == Some("ts".as_ref()) {
                *tsx = false;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(untagged)]
pub enum FileMatcher {
    #[default]
    None,
    Pattern(FilePattern),
    Multi(Vec<FileMatcher>),
}

impl FileMatcher {
    pub fn matches(&self, filename: &Path) -> Result<bool, Error> {
        match self {
            FileMatcher::None => Ok(false),

            FileMatcher::Pattern(re) => {
                let filename = if cfg!(target_os = "windows") {
                    filename.to_string_lossy().replace('\\', "/")
                } else {
                    filename.to_string_lossy().to_string()
                };

                Ok(re.is_match(&filename))
            }
            FileMatcher::Multi(ref v) => {
                //
                for m in v {
                    if m.matches(filename)? {
                        return Ok(true);
                    }
                }

                Ok(false)
            }
        }
    }
}

impl Config {
    pub fn matches(&self, filename: &Path) -> Result<bool, Error> {
        if let Some(ref exclude) = self.exclude {
            if exclude.matches(filename)? {
                return Ok(false);
            }
        }

        if let Some(ref include) = self.test {
            if include.matches(filename)? {
                return Ok(true);
            }
            return Ok(false);
        }

        Ok(true)
    }
}

/// One `BuiltConfig` per a directory with swcrc
#[non_exhaustive]
pub struct BuiltInput<P: Pass> {
    pub program: Program,
    pub pass: P,
    pub syntax: Syntax,
    pub target: EsVersion,
    /// Minification for **codegen**. Minifier transforms will be inserted into
    /// `pass`.
    pub minify: bool,
    pub external_helpers: bool,
    pub source_maps: SourceMapsConfig,
    pub input_source_map: InputSourceMap,
    pub is_module: IsModule,
    pub output_path: Option<PathBuf>,

    pub source_root: Option<String>,
    pub source_file_name: Option<String>,
    pub source_map_ignore_list: Option<FilePattern>,

    pub comments: Option<SingleThreadedComments>,
    pub preserve_comments: BoolOr<JsMinifyCommentOption>,

    pub inline_sources_content: bool,
    pub emit_source_map_columns: bool,

    pub output: JscOutputConfig,
    pub emit_assert_for_import_attributes: bool,
    pub emit_source_map_scopes: bool,
    pub codegen_inline_script: bool,
    pub flow_strip_script_like_module: bool,

    pub emit_isolated_dts: bool,
    pub unresolved_mark: Mark,
    #[cfg(feature = "module")]
    pub resolver: Option<(FileName, Arc<dyn ImportResolver>)>,
}

impl<P> BuiltInput<P>
where
    P: Pass,
{
    pub fn with_pass<N>(self, map: impl FnOnce(P) -> N) -> BuiltInput<N>
    where
        N: Pass,
    {
        BuiltInput {
            program: self.program,
            pass: map(self.pass),
            syntax: self.syntax,
            target: self.target,
            minify: self.minify,
            external_helpers: self.external_helpers,
            source_maps: self.source_maps,
            input_source_map: self.input_source_map,
            is_module: self.is_module,
            output_path: self.output_path,
            source_root: self.source_root,
            source_file_name: self.source_file_name,
            source_map_ignore_list: self.source_map_ignore_list,
            comments: self.comments,
            preserve_comments: self.preserve_comments,
            inline_sources_content: self.inline_sources_content,
            emit_source_map_columns: self.emit_source_map_columns,
            output: self.output,
            emit_assert_for_import_attributes: self.emit_assert_for_import_attributes,
            emit_source_map_scopes: self.emit_source_map_scopes,
            codegen_inline_script: self.codegen_inline_script,
            flow_strip_script_like_module: self.flow_strip_script_like_module,
            emit_isolated_dts: self.emit_isolated_dts,
            unresolved_mark: self.unresolved_mark,
            #[cfg(feature = "module")]
            resolver: self.resolver,
        }
    }
}

/// `jsc` in  `.swcrc`.
#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JscConfig {
    #[serde(default)]
    pub assumptions: Option<Assumptions>,

    #[serde(rename = "parser", default)]
    pub syntax: Option<Syntax>,

    #[serde(default)]
    pub transform: MergingOption<TransformConfig>,

    #[serde(default)]
    pub external_helpers: BoolConfig<false>,

    #[serde(default)]
    pub target: Option<EsVersion>,

    #[serde(default)]
    pub loose: BoolConfig<false>,

    #[serde(default)]
    pub keep_class_names: BoolConfig<false>,

    #[serde(default)]
    pub base_url: PathBuf,

    #[serde(default)]
    pub paths: Paths,

    #[serde(default)]
    pub minify: Option<JsMinifyOptions>,

    #[serde(default)]
    pub experimental: JscExperimental,

    #[serde(default)]
    #[cfg(feature = "lint")]
    pub lints: LintConfig,

    #[serde(default)]
    pub preserve_all_comments: BoolConfig<false>,

    #[serde(default)]
    pub output: JscOutputConfig,

    /// https://www.typescriptlang.org/tsconfig/#rewriteRelativeImportExtensions
    #[serde(default)]
    pub rewrite_relative_import_extensions: BoolConfig<false>,

    /// When `true`, symlinked paths are preserved in generated module
    /// specifiers instead of being canonicalized to their real paths.
    ///
    /// This is the config-level analogue of Node's `--preserve-symlinks`.
    /// Enable it when your project relies on symlinked source files (for
    /// example, a monorepo that symlinks shared sources into each package)
    /// and you want relative imports inside those files to continue to
    /// resolve against their symlinked location rather than the real path.
    #[serde(default)]
    pub preserve_symlinks: BoolConfig<false>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JscOutputConfig {
    #[serde(default)]
    pub charset: Option<OutputCharset>,

    #[serde(default)]
    pub preamble: String,

    #[serde(default)]
    pub preserve_annotations: BoolConfig<false>,

    #[serde(default)]
    pub source_map_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub enum OutputCharset {
    #[default]
    #[serde(rename = "utf8")]
    Utf8,
    #[serde(rename = "ascii")]
    Ascii,
}

/// `jsc.experimental` in `.swcrc`
#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JscExperimental {
    /// This requires cargo feature `plugin`.
    #[serde(default)]
    pub plugins: Option<Vec<PluginConfig>>,
    #[serde(default)]
    pub plugin_env_vars: Option<Vec<Atom>>,
    /// If true, keeps import assertions in the output.
    #[serde(default, alias = "keepImportAssertions")]
    pub keep_import_attributes: BoolConfig<false>,

    #[serde(default)]
    pub emit_assert_for_import_attributes: BoolConfig<false>,

    #[serde(default)]
    pub emit_source_map_scopes: BoolConfig<false>,
    /// Location where swc may stores its intermediate cache.
    /// Currently this is only being used for wasm plugin's bytecache.
    /// Path should be absolute directory, which will be created if not exist.
    /// This configuration behavior can change anytime under experimental flag
    /// and will not be considered as breaking changes.
    #[serde(default)]
    pub cache_root: Option<String>,

    #[serde(default)]
    pub run_plugin_first: BoolConfig<false>,

    #[serde(default)]
    pub disable_builtin_transforms_for_internal_testing: BoolConfig<false>,

    /// Emit TypeScript definitions for `.ts`, `.tsx` files.
    ///
    /// This requires `isolatedDeclartion` feature of TypeScript 5.5.
    #[serde(default)]
    pub emit_isolated_dts: BoolConfig<false>,

    #[serde(default)]
    pub disable_all_lints: BoolConfig<true>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub enum ErrorFormat {
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "normal")]
    #[default]
    Normal,
}

impl ErrorFormat {
    pub fn format(&self, err: &Error) -> String {
        match self {
            ErrorFormat::Normal => format!("{err:?}"),
            ErrorFormat::Json => {
                let mut map = serde_json::Map::new();

                map.insert("message".into(), serde_json::Value::String(err.to_string()));

                map.insert(
                    "stack".into(),
                    serde_json::Value::Array(
                        err.chain()
                            .skip(1)
                            .map(|err| err.to_string())
                            .map(serde_json::Value::String)
                            .collect(),
                    ),
                );

                serde_json::to_string(&map).unwrap()
            }
        }
    }
}

/// `paths` section of `tsconfig.json`.
pub type Paths = IndexMap<String, Vec<String>, FxBuildHasher>;
pub(crate) type CompiledPaths = Vec<(String, Vec<String>)>;

#[cfg(feature = "module")]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum ModuleConfig {
    #[serde(rename = "commonjs")]
    CommonJs(modules::common_js::Config),
    #[serde(rename = "umd")]
    Umd(modules::umd::Config),
    #[serde(rename = "amd")]
    Amd(modules::amd::Config),
    #[serde(rename = "systemjs")]
    SystemJs(modules::system_js::Config),
    #[serde(rename = "es6")]
    Es6(EsModuleConfig),
    #[serde(rename = "nodenext")]
    NodeNext(EsModuleConfig),
}

/// Stub enum when module feature is disabled.
/// Config will still deserialize but transforms won't run.
#[cfg(not(feature = "module"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum ModuleConfig {
    #[serde(rename = "commonjs")]
    CommonJs(serde_json::Value),
    #[serde(rename = "umd")]
    Umd(serde_json::Value),
    #[serde(rename = "amd")]
    Amd(serde_json::Value),
    #[serde(rename = "systemjs")]
    SystemJs(serde_json::Value),
    #[serde(rename = "es6")]
    Es6(serde_json::Value),
    #[serde(rename = "nodenext")]
    NodeNext(serde_json::Value),
}

#[cfg(feature = "module")]
impl ModuleConfig {
    pub fn build<'cmt>(
        cm: Arc<SourceMap>,
        comments: Option<&'cmt dyn Comments>,
        config: Option<ModuleConfig>,
        unresolved_mark: Mark,
        resolver: Option<(FileName, Arc<dyn ImportResolver>)>,
        caniuse: impl Fn(Feature) -> bool,
    ) -> Box<dyn Pass + 'cmt> {
        Self::build_with_assumptions(
            cm,
            comments,
            config,
            unresolved_mark,
            resolver,
            Assumptions::default(),
            caniuse,
        )
    }

    /// Builds the module transform using the supplied compiler assumptions.
    fn build_with_assumptions<'cmt>(
        cm: Arc<SourceMap>,
        comments: Option<&'cmt dyn Comments>,
        config: Option<ModuleConfig>,
        unresolved_mark: Mark,
        resolver: Option<(FileName, Arc<dyn ImportResolver>)>,
        assumptions: Assumptions,
        caniuse: impl Fn(Feature) -> bool,
    ) -> Box<dyn Pass + 'cmt> {
        let resolver = if let Some((base, resolver)) = resolver {
            Resolver::Real { base, resolver }
        } else {
            Resolver::Default
        };

        let support_block_scoping = caniuse(Feature::BlockScoping);
        let support_arrow = caniuse(Feature::ArrowFunctions);

        let transform_pass = match config {
            Some(ModuleConfig::CommonJs(config)) => {
                Box::new(modules::common_js::common_js_with_assumptions(
                    resolver,
                    unresolved_mark,
                    config,
                    modules::common_js::FeatureFlag {
                        support_block_scoping,
                        support_arrow,
                    },
                    assumptions,
                )) as Box<dyn Pass>
            }
            Some(ModuleConfig::Umd(config)) => Box::new(modules::umd::umd_with_assumptions(
                cm,
                resolver,
                unresolved_mark,
                config,
                modules::umd::FeatureFlag {
                    support_block_scoping,
                },
                assumptions,
            )),
            Some(ModuleConfig::Amd(config)) => Box::new(modules::amd::amd_with_assumptions(
                resolver,
                unresolved_mark,
                config,
                modules::amd::FeatureFlag {
                    support_block_scoping,
                    support_arrow,
                },
                comments,
                assumptions,
            )),
            Some(ModuleConfig::SystemJs(config)) => Box::new(modules::system_js::system_js(
                resolver,
                unresolved_mark,
                config,
            )),
            _ => Box::new(noop_pass()),
        };

        Box::new(transform_pass)
    }

    pub fn get_resolver(
        base_url: &Path,
        paths: CompiledPaths,
        base: &FileName,
        config: Option<&ModuleConfig>,
        preserve_symlinks: bool,
        base_dir: &Path,
    ) -> Option<(FileName, Arc<dyn ImportResolver>)> {
        let skip_resolver = base_url.as_os_str().is_empty() && paths.is_empty();

        if skip_resolver {
            let has_module_root = match config {
                Some(ModuleConfig::Amd(amd)) => amd.module_root.is_some(),
                _ => false,
            };
            if has_module_root {
                if let FileName::Real(v) = base {
                    let v = if v.is_absolute() {
                        v.clone()
                    } else {
                        base_dir.join(v)
                    };
                    return Some((
                        FileName::Real(v),
                        Arc::new(swc_ecma_transforms_module::path::NoopImportResolver),
                    ));
                }
            }
            return None;
        }

        let base = match base {
            FileName::Real(v) if !skip_resolver && !preserve_symlinks => {
                FileName::Real(v.canonicalize().unwrap_or_else(|_| v.to_path_buf()))
            }
            _ => base.clone(),
        };

        let base_url = base_url.to_path_buf();
        let resolver = match config {
            None => build_resolver(
                base_url,
                paths,
                false,
                &util::Config::default_js_ext(),
                preserve_symlinks,
            ),
            Some(ModuleConfig::Es6(config)) | Some(ModuleConfig::NodeNext(config)) => {
                build_resolver(
                    base_url,
                    paths,
                    config.config.resolve_fully,
                    &config.config.out_file_extension,
                    preserve_symlinks,
                )
            }
            Some(ModuleConfig::CommonJs(config)) => build_resolver(
                base_url,
                paths,
                config.resolve_fully,
                &config.out_file_extension,
                preserve_symlinks,
            ),
            Some(ModuleConfig::Umd(config)) => build_resolver(
                base_url,
                paths,
                config.config.resolve_fully,
                &config.config.out_file_extension,
                preserve_symlinks,
            ),
            Some(ModuleConfig::Amd(config)) => build_resolver(
                base_url,
                paths,
                config.config.resolve_fully,
                &config.config.out_file_extension,
                preserve_symlinks,
            ),
            Some(ModuleConfig::SystemJs(config)) => build_resolver(
                base_url,
                paths,
                config.resolve_fully,
                &config.out_file_extension,
                preserve_symlinks,
            ),
        };

        Some((base, resolver))
    }
}

/// Stub impl when module feature is disabled
#[cfg(not(feature = "module"))]
impl ModuleConfig {
    /// Returns a noop pass when module feature is disabled.
    pub fn build<'cmt>(
        _cm: Arc<SourceMap>,
        _comments: Option<&'cmt dyn Comments>,
        _config: Option<ModuleConfig>,
        _unresolved_mark: Mark,
        _caniuse: impl Fn(Feature) -> bool,
    ) -> Box<dyn Pass + 'cmt> {
        Box::new(noop_pass())
    }

    /// Returns None when module feature is disabled.
    #[allow(clippy::type_complexity)]
    pub fn get_resolver(
        _base_url: &Path,
        _paths: CompiledPaths,
        _base: &FileName,
        _config: Option<&ModuleConfig>,
        _preserve_symlinks: bool,
        _base_dir: &Path,
    ) -> Option<(FileName, Arc<dyn swc_ecma_loader::resolve::Resolve>)> {
        None
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TransformConfig {
    #[serde(default)]
    pub react: react::Options,

    #[serde(default)]
    pub react_compiler: BoolOrDataConfig<ReactCompilerConfig>,

    #[serde(default)]
    pub const_modules: Option<ConstModulesConfig>,

    #[serde(default)]
    pub optimizer: Option<OptimizerConfig>,

    #[serde(default)]
    pub legacy_decorator: BoolConfig<false>,

    #[serde(default)]
    pub decorator_metadata: BoolConfig<false>,

    #[serde(default)]
    pub hidden: HiddenTransformConfig,

    #[serde(default)]
    pub regenerator: regenerator::Config,

    #[serde(default)]
    #[deprecated]
    pub treat_const_enum_as_enum: BoolConfig<false>,

    /// https://www.typescriptlang.org/tsconfig#useDefineForClassFields
    #[serde(default)]
    pub use_define_for_class_fields: BoolConfig<true>,

    /// https://www.typescriptlang.org/tsconfig#verbatimModuleSyntax
    #[serde(default)]
    pub verbatim_module_syntax: BoolConfig<false>,

    #[serde(default)]
    pub decorator_version: Option<DecoratorVersion>,

    #[serde(default)]
    pub ts_enum_is_mutable: BoolConfig<false>,
}

/// Public `.swcrc` configuration for React Compiler.
///
/// This intentionally mirrors only a curated subset of upstream
/// `PluginOptions`. The nested `environment` object likewise exposes only a
/// curated subset of the compiler's environment configuration.
#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReactCompilerConfig {
    #[serde(default)]
    pub compilation_mode: Option<ReactCompilerCompilationMode>,

    #[serde(default)]
    pub panic_threshold: Option<ReactCompilerPanicThreshold>,

    #[serde(default)]
    pub target: Option<ReactCompilerTarget>,

    #[serde(default)]
    pub no_emit: Option<bool>,

    #[serde(default)]
    pub output_mode: Option<ReactCompilerOutputMode>,

    #[serde(default)]
    pub ignore_use_no_forget: Option<bool>,

    #[serde(default)]
    pub flow_suppressions: Option<bool>,

    #[serde(default)]
    pub enable_reanimated: Option<bool>,

    #[serde(default)]
    pub is_dev: Option<bool>,

    /// ESLint rules whose suppressions opt a function out of compilation.
    ///
    /// The compiler reads ESLint suppressions only when
    /// `environment.validateExhaustiveMemoizationDependencies` or
    /// `environment.validateHooksUsage` is `false`; otherwise this option has
    /// no effect. When unset, the compiler uses its default rules,
    /// `react-hooks/exhaustive-deps` and `react-hooks/rules-of-hooks`.
    #[serde(default)]
    pub eslint_suppression_rules: Option<Vec<String>>,

    #[serde(default)]
    pub custom_opt_out_directives: Option<Vec<String>>,

    #[serde(default)]
    pub gating: Option<ReactCompilerGatingConfig>,

    #[serde(default)]
    pub dynamic_gating: Option<ReactCompilerDynamicGatingConfig>,

    #[serde(default)]
    pub environment: Option<ReactCompilerEnvironmentConfig>,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerConfig {
    fn into_plugin_options(
        self,
        filename: Option<String>,
    ) -> swc_ecma_react_compiler::PluginOptions {
        let mut options = swc_ecma_react_compiler::default_plugin_options();
        options.filename = filename;

        if let Some(compilation_mode) = self.compilation_mode {
            options.compilation_mode = compilation_mode.as_str().into();
        }
        if let Some(panic_threshold) = self.panic_threshold {
            options.panic_threshold = panic_threshold.as_str().into();
        }
        if let Some(target) = self.target {
            options.target =
                swc_ecma_react_compiler::CompilerTarget::Version(target.as_str().into());
        }
        if let Some(no_emit) = self.no_emit {
            options.no_emit = no_emit;
        }
        if let Some(output_mode) = self.output_mode {
            options.output_mode = Some(output_mode.as_str().into());
        }
        if let Some(ignore_use_no_forget) = self.ignore_use_no_forget {
            options.ignore_use_no_forget = ignore_use_no_forget;
        }
        if let Some(flow_suppressions) = self.flow_suppressions {
            options.flow_suppressions = flow_suppressions;
        }
        if let Some(enable_reanimated) = self.enable_reanimated {
            options.enable_reanimated = enable_reanimated;
        }
        if let Some(is_dev) = self.is_dev {
            options.is_dev = is_dev;
        }
        if self.eslint_suppression_rules.is_some() {
            options.eslint_suppression_rules = self.eslint_suppression_rules;
        }
        if self.custom_opt_out_directives.is_some() {
            options.custom_opt_out_directives = self.custom_opt_out_directives;
        }
        if let Some(gating) = self.gating {
            options.gating = Some(gating.into());
        }
        if let Some(dynamic_gating) = self.dynamic_gating {
            options.dynamic_gating = Some(dynamic_gating.into());
        }
        if let Some(environment) = self.environment {
            environment.apply_to(&mut options);
        }

        options
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ReactCompilerCompilationMode {
    #[serde(rename = "infer")]
    Infer,
    #[serde(rename = "syntax")]
    Syntax,
    #[serde(rename = "annotation")]
    Annotation,
    #[serde(rename = "all")]
    All,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerCompilationMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Infer => "infer",
            Self::Syntax => "syntax",
            Self::Annotation => "annotation",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ReactCompilerPanicThreshold {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "critical_errors")]
    CriticalErrors,
    #[serde(rename = "all_errors")]
    AllErrors,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerPanicThreshold {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::CriticalErrors => "critical_errors",
            Self::AllErrors => "all_errors",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ReactCompilerTarget {
    #[serde(rename = "17")]
    React17,
    #[serde(rename = "18")]
    React18,
    #[serde(rename = "19")]
    React19,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerTarget {
    fn as_str(self) -> &'static str {
        match self {
            Self::React17 => "17",
            Self::React18 => "18",
            Self::React19 => "19",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ReactCompilerOutputMode {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "ssr")]
    Ssr,
    #[serde(rename = "lint")]
    Lint,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerOutputMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Ssr => "ssr",
            Self::Lint => "lint",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReactCompilerGatingConfig {
    pub source: String,
    pub import_specifier_name: String,
}

#[cfg(feature = "react-compiler")]
impl From<ReactCompilerGatingConfig> for swc_ecma_react_compiler::GatingConfig {
    fn from(config: ReactCompilerGatingConfig) -> Self {
        Self {
            source: config.source,
            import_specifier_name: config.import_specifier_name,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReactCompilerDynamicGatingConfig {
    pub source: String,
}

#[cfg(feature = "react-compiler")]
impl From<ReactCompilerDynamicGatingConfig> for swc_ecma_react_compiler::DynamicGatingConfig {
    fn from(config: ReactCompilerDynamicGatingConfig) -> Self {
        Self {
            source: config.source,
        }
    }
}

/// Curated subset of the React Compiler `environment` options exposed through
/// the SWC config, mirroring Babel's `reactCompiler.environment` object.
///
/// Only fields wired end-to-end into the compiler are exposed here. A field
/// left unset (`None`) leaves the compiler default untouched, so a partial
/// object such as `{ "enableFunctionOutlining": false }` overrides only that
/// setting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReactCompilerEnvironmentConfig {
    /// Extract anonymous functions that do not close over local variables into
    /// top-level helper functions. Maps to the compiler's
    /// `environment.enable_function_outlining` (default `true`).
    #[serde(default)]
    pub enable_function_outlining: Option<bool>,

    /// Validate that manual memoization dependencies are exhaustive. Maps to
    /// the compiler's
    /// `environment.validate_exhaustive_memoization_dependencies`
    /// (default `true`).
    ///
    /// The compiler reads ESLint suppressions (see
    /// `reactCompiler.eslintSuppressionRules`) only when this flag or
    /// `validateHooksUsage` is `false`. While both are `true`, a suppression
    /// comment such as `// eslint-disable-next-line
    /// react-hooks/exhaustive-deps` does not opt a function out of
    /// compilation.
    #[serde(default)]
    pub validate_exhaustive_memoization_dependencies: Option<bool>,

    /// Validate that hooks are used according to the Rules of Hooks. Maps to
    /// the compiler's `environment.validate_hooks_usage` (default `true`).
    ///
    /// See `validateExhaustiveMemoizationDependencies` for how this flag
    /// interacts with `reactCompiler.eslintSuppressionRules`.
    #[serde(default)]
    pub validate_hooks_usage: Option<bool>,

    /// Report synchronous `setState` calls in an effect body. Maps to the
    /// compiler's `environment.validate_no_set_state_in_effects` (default
    /// `false`). Backs the `set-state-in-effect` rule of
    /// `eslint-plugin-react-hooks`.
    #[serde(default)]
    pub validate_no_set_state_in_effects: Option<bool>,

    /// Report components that are created during render. Maps to the
    /// compiler's `environment.validate_static_components` (default
    /// `false`). Backs the `static-components` rule of
    /// `eslint-plugin-react-hooks`.
    #[serde(default)]
    pub validate_static_components: Option<bool>,

    /// Report calls to known impure functions, such as `Date.now()`, during
    /// render. Maps to the compiler's
    /// `environment.validate_no_impure_functions_in_render` (default
    /// `false`). Backs the `purity` rule of `eslint-plugin-react-hooks`.
    #[serde(default)]
    pub validate_no_impure_functions_in_render: Option<bool>,

    /// Report JSX inside a `try` statement. Maps to the compiler's
    /// `environment.validate_no_jsx_in_try_statements` (default `false`).
    #[serde(default, rename = "validateNoJSXInTryStatements")]
    pub validate_no_jsx_in_try_statements: Option<bool>,

    /// Report functions that mutate known mutable values and that are
    /// passed where the value is frozen. Maps to the compiler's
    /// `environment.validate_no_freezing_known_mutable_functions` (default
    /// `false`).
    #[serde(default)]
    pub validate_no_freezing_known_mutable_functions: Option<bool>,

    /// Report values that an effect derives from props or state and stores
    /// in state. Maps to the compiler's
    /// `environment.validate_no_derived_computations_in_effects` (default
    /// `false`).
    #[serde(default)]
    pub validate_no_derived_computations_in_effects: Option<bool>,

    /// Report calls to capitalized functions, which are probably components,
    /// during render. The list contains the capitalized names that are
    /// allowed. Maps to the compiler's
    /// `environment.validate_no_capitalized_calls` (default `null`, which
    /// disables the validation). `eslint-plugin-react-hooks` sets `[]`.
    #[serde(default)]
    pub validate_no_capitalized_calls: Option<Vec<String>>,
}

#[cfg(feature = "react-compiler")]
impl ReactCompilerEnvironmentConfig {
    /// Apply the set (`Some`) overrides onto the compiler options' environment,
    /// leaving unset fields at their existing (default) values.
    ///
    /// This mutates the public `environment` field in place rather than naming
    /// the upstream `EnvironmentConfig` type, so the config layer does not
    /// require that type to be re-exported.
    fn apply_to(self, options: &mut swc_ecma_react_compiler::PluginOptions) {
        if let Some(enable_function_outlining) = self.enable_function_outlining {
            options.environment.enable_function_outlining = enable_function_outlining;
        }
        if let Some(validate) = self.validate_exhaustive_memoization_dependencies {
            options
                .environment
                .validate_exhaustive_memoization_dependencies = validate;
        }
        if let Some(validate_hooks_usage) = self.validate_hooks_usage {
            options.environment.validate_hooks_usage = validate_hooks_usage;
        }
        if let Some(validate) = self.validate_no_set_state_in_effects {
            options.environment.validate_no_set_state_in_effects = validate;
        }
        if let Some(validate) = self.validate_static_components {
            options.environment.validate_static_components = validate;
        }
        if let Some(validate) = self.validate_no_impure_functions_in_render {
            options.environment.validate_no_impure_functions_in_render = validate;
        }
        if let Some(validate) = self.validate_no_jsx_in_try_statements {
            options.environment.validate_no_jsx_in_try_statements = validate;
        }
        if let Some(validate) = self.validate_no_freezing_known_mutable_functions {
            options
                .environment
                .validate_no_freezing_known_mutable_functions = validate;
        }
        if let Some(validate) = self.validate_no_derived_computations_in_effects {
            options
                .environment
                .validate_no_derived_computations_in_effects = validate;
        }
        if self.validate_no_capitalized_calls.is_some() {
            options.environment.validate_no_capitalized_calls = self.validate_no_capitalized_calls;
        }
    }
}

#[cfg(feature = "react-compiler")]
fn react_compiler_options(
    config: BoolOrDataConfig<ReactCompilerConfig>,
    base: &FileName,
) -> Option<swc_ecma_react_compiler::PluginOptions> {
    let filename = Some(base.to_string());

    match config.into_inner()? {
        BoolOr::Bool(true) => {
            let mut options = swc_ecma_react_compiler::default_plugin_options();
            options.filename = filename;
            Some(options)
        }
        BoolOr::Data(config) => Some(config.into_plugin_options(filename)),
        BoolOr::Bool(false) => None,
    }
}

#[cfg(feature = "react-compiler")]
fn emit_react_compiler_diagnostics(
    handler: &Handler,
    diagnostics: &[swc_ecma_react_compiler::diagnostics::DiagnosticMessage],
) {
    for diagnostic in diagnostics {
        let span = diagnostic
            .span
            .map(|(lo, hi)| Span::new(BytePos(lo), BytePos(hi)));

        match (&diagnostic.severity, span) {
            (swc_ecma_react_compiler::diagnostics::Severity::Error, Some(span)) => {
                handler.struct_span_err(span, &diagnostic.message).emit()
            }
            (swc_ecma_react_compiler::diagnostics::Severity::Error, None) => {
                handler.struct_err(&diagnostic.message).emit()
            }
            (swc_ecma_react_compiler::diagnostics::Severity::Warning, Some(span)) => {
                handler.struct_span_warn(span, &diagnostic.message).emit()
            }
            (swc_ecma_react_compiler::diagnostics::Severity::Warning, None) => {
                handler.struct_warn(&diagnostic.message).emit()
            }
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HiddenTransformConfig {
    #[serde(default)]
    pub jest: BoolConfig<false>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ConstModulesConfig {
    #[serde(default)]
    pub globals: FxHashMap<Atom, FxHashMap<Atom, BytesStr>>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OptimizerConfig {
    #[serde(default)]
    pub globals: Option<GlobalPassOption>,

    #[serde(default)]
    pub simplify: Option<SimplifyOption>,

    #[serde(default)]
    pub jsonify: Option<JsonifyOption>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SimplifyOption {
    Bool(bool),
    Json(SimplifyJsonOption),
}

impl Default for SimplifyOption {
    fn default() -> Self {
        SimplifyOption::Bool(true)
    }
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SimplifyJsonOption {
    #[serde(default = "default_preserve_imports_with_side_effects")]
    pub preserve_imports_with_side_effects: bool,
}

fn default_preserve_imports_with_side_effects() -> bool {
    true
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JsonifyOption {
    #[serde(default = "default_jsonify_min_cost")]
    pub min_cost: usize,
}

fn default_jsonify_min_cost() -> usize {
    1024
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, Merge)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ErrorConfig {
    pub filename: BoolConfig<true>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GlobalPassOption {
    #[serde(default)]
    pub vars: IndexMap<Atom, Atom, FxBuildHasher>,
    #[serde(default)]
    pub envs: GlobalInliningPassEnvs,

    #[serde(default)]
    pub typeofs: FxHashMap<Atom, Atom>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GlobalInliningPassEnvs {
    List(FxHashSet<String>),
    Map(FxHashMap<Atom, Atom>),
}

impl Default for GlobalInliningPassEnvs {
    fn default() -> Self {
        GlobalInliningPassEnvs::List(Default::default())
    }
}

impl GlobalPassOption {
    pub fn build(self, cm: &SourceMap, handler: &Handler) -> impl 'static + Pass {
        type ValuesMap = Arc<FxHashMap<Atom, Expr>>;

        /// Parsed in `cm` so that a syntax error keeps its position, but the
        /// spans are dropped because the caller memoizes the result.
        fn expr(cm: &SourceMap, handler: &Handler, src: String) -> Box<Expr> {
            let fm = cm.new_source_file(FileName::Anon.into(), src);

            let mut errors = Vec::new();
            let expr = parse_file_as_expr(
                &fm,
                Syntax::Es(Default::default()),
                Default::default(),
                None,
                &mut errors,
            );

            for e in errors {
                e.into_diagnostic(handler).emit()
            }

            match expr {
                Ok(v) => drop_span(v),
                _ => panic!("{} is not a valid expression", fm.src),
            }
        }

        fn mk_map(
            cm: &SourceMap,
            handler: &Handler,
            values: impl Iterator<Item = (Atom, Atom)>,
            is_env: bool,
        ) -> ValuesMap {
            let mut m = HashMap::default();

            for (k, v) in values {
                let v = if is_env {
                    format!("'{v}'")
                } else {
                    (*v).into()
                };
                let v_str = v.clone();

                let e = expr(cm, handler, v_str);

                m.insert((*k).into(), *e);
            }

            Arc::new(m)
        }

        let env_map = if cfg!(target_arch = "wasm32") {
            Arc::new(Default::default())
        } else {
            match &self.envs {
                GlobalInliningPassEnvs::List(env_list) => {
                    static CACHE: Lazy<DashMap<Vec<String>, ValuesMap, FxBuildHasher>> =
                        Lazy::new(Default::default);

                    let cache_key = env_list.iter().cloned().collect::<Vec<_>>();
                    if let Some(v) = CACHE.get(&cache_key).as_deref().cloned() {
                        v
                    } else {
                        let map = mk_map(
                            cm,
                            handler,
                            env::vars()
                                .filter(|(k, _)| env_list.contains(k))
                                .map(|(k, v)| (k.into(), v.into())),
                            true,
                        );
                        CACHE.insert(cache_key, map.clone());
                        map
                    }
                }

                GlobalInliningPassEnvs::Map(map) => {
                    static CACHE: Lazy<DashMap<Vec<(Atom, Atom)>, ValuesMap, FxBuildHasher>> =
                        Lazy::new(Default::default);

                    let mut cache_key = map
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect::<Vec<_>>();
                    cache_key.sort_unstable();
                    if let Some(v) = CACHE.get(&cache_key) {
                        (*v).clone()
                    } else {
                        let map = mk_map(
                            cm,
                            handler,
                            map.iter().map(|(k, v)| (k.clone(), v.clone())),
                            false,
                        );
                        CACHE.insert(cache_key, map.clone());
                        map
                    }
                }
            }
        };

        let global_exprs = {
            static CACHE: Lazy<DashMap<Vec<(Atom, Atom)>, GlobalExprMap, FxBuildHasher>> =
                Lazy::new(Default::default);

            let cache_key = self
                .vars
                .iter()
                .filter(|(k, _)| k.contains('.'))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>();

            if let Some(v) = CACHE.get(&cache_key) {
                (*v).clone()
            } else {
                let map = self
                    .vars
                    .iter()
                    .filter(|(k, _)| k.contains('.'))
                    .map(|(k, v)| {
                        (
                            NodeIgnoringSpan::owned(*expr(cm, handler, k.to_string())),
                            *expr(cm, handler, v.to_string()),
                        )
                    })
                    .collect::<FxHashMap<_, _>>();
                let map = Arc::new(map);
                CACHE.insert(cache_key, map.clone());
                map
            }
        };

        let global_map = {
            static CACHE: Lazy<DashMap<Vec<(Atom, Atom)>, ValuesMap, FxBuildHasher>> =
                Lazy::new(Default::default);

            let cache_key = self
                .vars
                .iter()
                .filter(|(k, _)| !k.contains('.'))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>();
            if let Some(v) = CACHE.get(&cache_key) {
                (*v).clone()
            } else {
                let map = mk_map(
                    cm,
                    handler,
                    self.vars.into_iter().filter(|(k, _)| !k.contains('.')),
                    false,
                );
                CACHE.insert(cache_key, map.clone());
                map
            }
        };

        inline_globals(env_map, global_map, global_exprs, Arc::new(self.typeofs))
    }
}

pub(crate) fn default_env_name() -> String {
    if let Ok(v) = env::var("SWC_ENV") {
        return v;
    }

    match env::var("NODE_ENV") {
        Ok(v) => v,
        Err(_) => "development".into(),
    }
}

#[cfg(feature = "module")]
fn build_resolver(
    mut base_url: PathBuf,
    paths: CompiledPaths,
    resolve_fully: bool,
    file_extension: &str,
    preserve_symlinks: bool,
) -> SwcImportResolver {
    static CACHE: Lazy<
        DashMap<(PathBuf, CompiledPaths, bool, String, bool), SwcImportResolver, FxBuildHasher>,
    > = Lazy::new(Default::default);

    // On Windows, we need to normalize path as UNC path.
    if cfg!(target_os = "windows") {
        base_url = base_url
            .canonicalize()
            .with_context(|| {
                format!(
                    "failed to canonicalize jsc.baseUrl(`{}`)\nThis is required on Windows \
                     because of UNC path.",
                    base_url.display()
                )
            })
            .unwrap();
    }

    if let Some(cached) = CACHE.get(&(
        base_url.clone(),
        paths.clone(),
        resolve_fully,
        file_extension.to_owned(),
        preserve_symlinks,
    )) {
        return cached.clone();
    }

    let r = {
        let r = NodeModulesResolver::without_node_modules(
            swc_ecma_loader::TargetEnv::Node,
            Default::default(),
            true,
        );

        let r = CachingResolver::new(1024, r);

        let r = TsConfigResolver::new(r, base_url.clone(), paths.clone());
        let r = CachingResolver::new(256, r);

        let cfg = modules::path::Config {
            base_dir: Some(base_url.clone()),
            resolve_fully,
            file_extension: file_extension.to_owned(),
        };
        let r = if preserve_symlinks {
            NodeImportResolver::with_config_preserving_symlinks(r, cfg)
        } else {
            NodeImportResolver::with_config(r, cfg)
        };
        Arc::new(r)
    };

    CACHE.insert(
        (
            base_url,
            paths,
            resolve_fully,
            file_extension.to_owned(),
            preserve_symlinks,
        ),
        r.clone(),
    );

    r
}
