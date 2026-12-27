//! Verifies that minified `script` and `style` contents keep their HTML
//! boundaries and their decoded values when the output is parsed again.

#![deny(warnings)]

use std::path::PathBuf;

use swc_common::{
    comments::SingleThreadedComments, input::StringInput, FileName, SourceMap, GLOBALS,
};
use swc_css_ast::Token;
use swc_ecma_ast::{EsVersion, Regex, Str, Tpl};
use swc_ecma_visit::{Visit, VisitWith};
use swc_html_ast::{Child, Document, Element, Namespace};
use swc_html_codegen::{
    writer::basic::{BasicHtmlWriter, BasicHtmlWriterConfig},
    CodeGenerator, CodegenConfig, Emit,
};
use swc_html_minifier::{
    minify_document, minify_document_with_custom_css_minifier,
    option::{MinifyCssOption, MinifyOptions},
    CssMinificationMode, MinifyCss,
};
use swc_html_parser::{error::ErrorKind, parse_file_as_document};

/// Parses a document and returns the kinds of all recovered errors.
fn parse(cm: &SourceMap, html: &str) -> (Document, Vec<ErrorKind>) {
    let fm = cm.new_source_file(FileName::Anon.into(), html.to_string());
    let mut errors = Vec::new();
    let document = parse_file_as_document(&fm, Default::default(), &mut errors).unwrap();

    (
        document,
        errors
            .into_iter()
            .map(|error| error.into_inner().1)
            .collect(),
    )
}

fn print(document: &Document) -> String {
    let mut html = String::new();
    let wr = BasicHtmlWriter::new(&mut html, None, BasicHtmlWriterConfig::default());

    CodeGenerator::new(
        wr,
        CodegenConfig {
            scripting_enabled: false,
            minify: true,
            ..Default::default()
        },
    )
    .emit(document)
    .unwrap();

    html
}

/// Describes the tree without spans. Text in `script` and `style` is passed to
/// `raw_text`, and whitespace between elements is ignored.
fn describe(
    children: &[Child],
    parent: Option<&Element>,
    raw_text: &dyn Fn(&Element, &str) -> String,
    out: &mut Vec<String>,
) {
    for child in children {
        match child {
            Child::Element(element) => {
                // Attribute order and minified attribute values are not
                // relevant here.
                out.push(format!("<{:?} {}>", element.namespace, element.tag_name));
                describe(&element.children, Some(element), raw_text, out);
                out.push(format!("</{}>", element.tag_name));
            }
            Child::Text(text) => match parent {
                Some(parent) if matches!(&*parent.tag_name, "script" | "style") => {
                    out.push(raw_text(parent, &text.data));
                }
                _ if text.data.trim().is_empty() => {}
                _ => out.push(format!("{:?}", text.data.trim())),
            },
            Child::Comment(comment) => out.push(format!("<!--{}-->", comment.data)),
            _ => {}
        }
    }
}

fn describe_document(
    document: &Document,
    raw_text: &dyn Fn(&Element, &str) -> String,
) -> Vec<String> {
    let mut out = Vec::new();

    describe(&document.children, None, raw_text, &mut out);

    out
}

/// Collects the decoded values of literals in source order.
#[derive(Default)]
struct JsValues(Vec<String>);

impl Visit for JsValues {
    fn visit_regex(&mut self, n: &Regex) {
        // Escaping these characters does not change what the pattern matches.
        let exp = n.exp.replace("\\x21", "!").replace("\\x2d", "-");

        self.0.push(format!("regex {exp}/{}", n.flags));
    }

    fn visit_str(&mut self, n: &Str) {
        self.0.push(format!("text {:?}", n.value));
    }

    fn visit_tpl(&mut self, n: &Tpl) {
        for quasi in &n.quasis {
            // The minifier can turn a template without expressions into a
            // string.
            self.0
                .push(format!("text {:?}", quasi.cooked.as_ref().unwrap()));
        }

        n.exprs.visit_with(self);
    }

    fn visit_tagged_tpl(&mut self, n: &swc_ecma_ast::TaggedTpl) {
        for quasi in &n.tpl.quasis {
            self.0.push(format!("raw {:?}", quasi.raw));
        }

        n.tpl.exprs.visit_with(self);
    }
}

/// Returns the decoded literals of a script or the decoded tokens of a style.
fn decoded_values(element: &Element, text: &str) -> String {
    let cm = SourceMap::default();
    let fm = cm.new_source_file(FileName::Anon.into(), text.to_string());
    let type_attribute = element
        .attributes
        .iter()
        .find(|attribute| attribute.name == "type")
        .and_then(|attribute| attribute.value.as_deref());

    if element.tag_name == "style" || type_attribute == Some("text/custom-css") {
        let comments = SingleThreadedComments::default();
        let lexer = swc_css_parser::lexer::Lexer::new(
            StringInput::from(&*fm),
            Some(&comments),
            Default::default(),
        );
        let values = lexer
            .filter_map(|token| match token.token {
                Token::String { value, .. } | Token::Url { value, .. } => {
                    Some(format!("text {value}"))
                }
                Token::Ident { value, .. } => Some(format!("ident {value}")),
                Token::Delim { value } => Some(format!("delim {value}")),
                Token::BadString { raw } | Token::BadUrl { raw } => {
                    panic!("invalid token `{raw}` in `{text}`")
                }
                _ => None,
            })
            .collect::<Vec<_>>();

        return format!("{values:?}");
    }

    let mut errors = Vec::new();
    let program = swc_ecma_parser::parse_file_as_program(
        &fm,
        Default::default(),
        EsVersion::latest(),
        None,
        &mut errors,
    )
    .unwrap_or_else(|error| panic!("{error:?} in `{text}`"));

    assert!(errors.is_empty(), "{errors:?} in `{text}`");

    let mut values = JsValues::default();

    program.visit_with(&mut values);

    format!("{:?}", values.0)
}

#[testing::fixture("tests/fixture/element/*-boundary-escape*/input.html")]
fn boundary_escape_round_trip(input: PathBuf) {
    let cm = SourceMap::default();
    let config = match std::fs::read_to_string(input.with_file_name("config.json")) {
        Ok(config) => serde_json::from_str(&config).unwrap(),
        Err(_) => MinifyOptions::default(),
    };

    let (mut document, errors) = parse(&cm, &std::fs::read_to_string(&input).unwrap());

    assert_eq!(errors, []);

    let source_values = describe_document(&document, &decoded_values);

    GLOBALS.set(&Default::default(), || {
        minify_document(&mut document, &config);
    });

    let output = print(&document);
    let (reparsed, errors) = parse(&cm, &output);

    // The content of an SVG `script` or `style` is not raw text. There, `<\` is
    // a recoverable error, and the tokenizer keeps both characters as text.
    let svg_escapes = describe_document(&document, &|element, text| {
        if element.namespace == Namespace::SVG {
            text.to_string()
        } else {
            String::new()
        }
    })
    .iter()
    .map(|text| text.matches("<\\").count())
    .sum::<usize>();

    assert_eq!(
        errors,
        vec![ErrorKind::InvalidFirstCharacterOfTagName; svg_escapes],
        "{output}"
    );

    // The HTML parser must see exactly the text that the minifier produced.
    let exact_text = |_: &Element, text: &str| text.to_string();

    assert_eq!(
        describe_document(&document, &exact_text),
        describe_document(&reparsed, &exact_text),
        "{output}"
    );

    // The values must not differ from the values in the original source.
    assert_eq!(
        source_values,
        describe_document(&reparsed, &decoded_values),
        "{output}"
    );
}

/// A custom CSS minifier that decodes escapes without knowing about HTML.
struct DecodingCssMinifier;

impl MinifyCss for DecodingCssMinifier {
    type Options = ();

    fn minify_css(
        &self,
        _: &MinifyCssOption<Self::Options>,
        data: String,
        _: CssMinificationMode,
    ) -> Option<String> {
        Some(data.replace("\\3c", "<"))
    }
}

/// The fixtures can only use the default CSS minifier.
#[test]
fn custom_css_minifier_output_is_escaped() {
    let cm = SourceMap::default();
    let (mut document, errors) = parse(
        &cm,
        r#"<!doctype html><title>t</title><style>a{content:"\3c/STYLE>"}</style><p style="content:'\3c/style>'">"#,
    );

    assert_eq!(errors, []);

    minify_document_with_custom_css_minifier(
        &mut document,
        &MinifyOptions::default(),
        &DecodingCssMinifier,
    );

    assert_eq!(
        print(&document),
        r#"<!doctype html><title>t</title><style>a{content:"<\/STYLE>"}</style><p style="content:'</style>'">"#
    );
}

/// `<`, `/` and `style` must stay separate tokens in a custom property.
#[test]
fn custom_property_tokens_are_preserved() {
    let cm = SourceMap::default();
    let (mut document, _) = parse(
        &cm,
        "<!doctype html><title>t</title><style>:root { --x: </**//style >; }</style>",
    );

    GLOBALS.set(&Default::default(), || {
        minify_document(&mut document, &MinifyOptions::default());
    });

    let output = print(&document);
    let (reparsed, errors) = parse(&cm, &output);
    let tree = describe_document(&reparsed, &decoded_values).join("");

    assert_eq!(errors, []);
    assert!(
        tree.contains(r#""delim <", "delim /", "ident style", "delim >""#),
        "{tree}"
    );
}
