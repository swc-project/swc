use std::collections::HashMap;

use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use swc_atoms::Atom;
use swc_common::{errors::HANDLER, sync::Lrc, FileName, SourceMap};
use swc_ecma_ast::{Expr, Ident};
use swc_ecma_parser::{parse_file_as_expr, Syntax};
use swc_ecma_utils::quote_ident;

use super::super::util;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub globals: HashMap<String, String>,

    #[serde(flatten, default)]
    pub config: util::Config,
}

impl Config {
    pub(super) fn build(self, cm: Lrc<SourceMap>) -> BuiltConfig {
        BuiltConfig {
            config: self.config,
            globals: self
                .globals
                .into_iter()
                .map(|(k, v)| {
                    let parse = |s| {
                        let fm = cm.new_source_file(
                            FileName::Internal(format!("<umd-config-{s}.js>")).into(),
                            s,
                        );

                        parse_file_as_expr(
                            &fm,
                            Syntax::default(),
                            Default::default(),
                            None,
                            &mut Vec::new(),
                        )
                        .map_err(|e| {
                            if HANDLER.is_set() {
                                HANDLER.with(|h| e.into_diagnostic(h).emit());
                            }
                        })
                        .unwrap()
                    };
                    (k, parse(v))
                })
                .collect(),
        }
    }
}
#[derive(Clone)]
pub(super) struct BuiltConfig {
    #[allow(dead_code)]
    pub globals: FxHashMap<String, Box<Expr>>,
    pub config: util::Config,
}

impl BuiltConfig {
    pub fn global_name(&self, src: &str) -> Atom {
        let segment = src.rsplit('/').next().unwrap();
        to_camel_case(segment).into()
    }

    pub fn determine_export_name(&self, filename: Lrc<FileName>) -> Ident {
        match &*filename {
            FileName::Real(ref path) => {
                let s = match path.file_stem() {
                    Some(stem) => self.global_name(&stem.to_string_lossy()),
                    None => self.global_name(&path.display().to_string()),
                };

                quote_ident!(s).into()
            }
            FileName::Custom(s) => {
                let s = self.global_name(s);
                quote_ident!(s).into()
            }
            _ => unimplemented!("determine_export_name({:?})", filename),
        }
    }
}

/// Converts a module name segment to camelCase.
fn to_camel_case(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    let mut first_word = true;
    let mut word_start = true;
    let mut after_lower = false;
    let mut prev: Option<char> = None;

    for ch in segment.chars() {
        if !ch.is_alphanumeric() {
            if prev.is_some() {
                word_start = true;
            }
            after_lower = false;
            prev = None;
            continue;
        }
        if let Some(p) = prev {
            let boundary = (after_lower && ch.is_uppercase())
                || (p.is_alphabetic() && ch.is_numeric())
                || (p.is_numeric() && ch.is_alphabetic());
            if boundary {
                word_start = true;
            }
        }
        if ch.is_numeric() {
            after_lower = false;
        } else if ch.is_lowercase() {
            after_lower = true;
        }
        if word_start {
            if first_word {
                out.extend(ch.to_lowercase());
                first_word = false;
            } else {
                out.extend(ch.to_uppercase());
            }
            word_start = false;
        } else {
            out.extend(ch.to_lowercase());
        }
        prev = Some(ch);
    }

    out
}

#[cfg(test)]
mod tests {
    use super::to_camel_case;

    #[test]
    fn camel_case_conversions() {
        for (input, expected) in [
            ("fooBar", "fooBar"),
            ("FOO_BAR", "fooBar"),
            ("Foo Bar", "fooBar"),
            ("foo_bar", "fooBar"),
            ("Foo bar", "fooBar"),
            ("foo-bar", "fooBar"),
            ("FooBar", "fooBar"),
            ("FooBar3", "fooBar3"),
            ("Foo-Bar", "fooBar"),
            ("foo.bar", "fooBar"),
            ("---foo---bar---", "fooBar"),
            ("123foo", "123Foo"),
            ("PTUs", "ptus"),
            ("SDUs", "sdus"),
            ("fooBAR", "fooBAR"),
            (
                "exportClassNameWithObjectUMD.ts",
                "exportClassNameWithObjectUMDTs",
            ),
            ("", ""),
        ] {
            assert_eq!(to_camel_case(input), expected, "input: {input:?}");
        }
    }
}
