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
    #[derive(Clone, Copy)]
    enum State {
        /// Before any alphanumeric character has been emitted.
        Leading,
        /// Immediately after a separator or digit once output has started.
        NextWord,
        /// Inside a word; tracks whether the previous character was lowercase.
        InWord { prev_lower: bool },
    }

    let mut state = State::Leading;
    let mut out = String::with_capacity(segment.len());

    for ch in segment.chars() {
        if !ch.is_alphanumeric() {
            if !matches!(state, State::Leading) {
                state = State::NextWord;
            }
            continue;
        }

        if ch.is_numeric() {
            out.push(ch);
            state = State::NextWord;
            continue;
        }

        let capitalize = match state {
            State::Leading => false,
            State::NextWord => true,
            State::InWord { prev_lower } => prev_lower && ch.is_uppercase(),
        };

        if capitalize {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch.to_ascii_lowercase());
        }
        state = State::InWord {
            prev_lower: ch.is_lowercase(),
        };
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
            ("fooBAR", "fooBar"),
            ("", ""),
        ] {
            assert_eq!(to_camel_case(input), expected, "input: {input:?}");
        }
    }
}
