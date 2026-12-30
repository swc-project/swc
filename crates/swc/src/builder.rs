use swc_common::{comments::Comments, sync::Lrc, util::take::Take, Mark, SourceMap};
use swc_config::types::BoolOrDataConfig;
use swc_ecma_ast::{Pass, Program};
use swc_ecma_minifier::option::{terser::TerserTopLevelOptions, MinifyOptions};
use swc_ecma_transforms::{hygiene::hygiene_with_config, resolver};
use swc_ecma_visit::VisitMutWith;

use crate::config::{JsMinifyOptions, ModuleConfig};

pub struct MinifierPass<'a> {
    pub options: Option<JsMinifyOptions>,
    pub cm: Lrc<SourceMap>,
    pub comments: Option<&'a dyn Comments>,
    pub top_level_mark: Mark,
}

impl Pass for MinifierPass<'_> {
    fn process(&mut self, n: &mut Program) {
        if let Some(options) = &self.options {
            let opts = MinifyOptions {
                compress: options
                    .compress
                    .clone()
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    })
                    .map(|mut v| {
                        if v.const_to_let.is_none() {
                            v.const_to_let = Some(true);
                        }
                        if v.toplevel.is_none() && n.is_module() {
                            v.toplevel = Some(TerserTopLevelOptions::Bool(true));
                        }

                        if n.is_script() {
                            v.module = false;
                        }

                        v.into_config(self.cm.clone())
                    }),
                mangle: options
                    .mangle
                    .clone()
                    .unwrap_as_option(|default| match default {
                        Some(true) => Some(Default::default()),
                        _ => None,
                    }),
                ..Default::default()
            };

            if opts.compress.is_none() && opts.mangle.is_none() {
                return;
            }

            n.visit_mut_with(&mut hygiene_with_config(
                swc_ecma_transforms_base::hygiene::Config {
                    top_level_mark: self.top_level_mark,
                    ..swc_ecma_transforms_base::hygiene::Config::hygiene_default()
                },
            ));

            let unresolved_mark = Mark::new();
            let top_level_mark = Mark::new();

            n.visit_mut_with(&mut resolver(unresolved_mark, top_level_mark, false));

            *n = swc_ecma_minifier::optimize(
                n.take(),
                self.cm.clone(),
                self.comments.as_ref().map(|v| v as &dyn Comments),
                None,
                &opts,
                &swc_ecma_minifier::option::ExtraOptions {
                    unresolved_mark,
                    top_level_mark,
                    mangle_name_cache: None,
                },
            )
        }
    }
}

/// Applies the defaults of `jsc.minify` that depend on the input program and on
/// the other options.
///
/// - `default_top_level` is the default of `toplevel` for the compressor, the
///   mangler, and the minifier.
/// - `module` is `module` of `.swcrc`. The compressor uses ES module semantics
///   when the output is an ES module.
/// - `keep_fnames` and `keep_classnames` are copied to the compressor and the
///   mangler.
pub(crate) fn normalize_js_minify_options(
    mut js_minify: Option<JsMinifyOptions>,
    default_top_level: bool,
    module: Option<&ModuleConfig>,
) -> Option<JsMinifyOptions> {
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
                    module,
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

    js_minify
}
