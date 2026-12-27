//! Protection of HTML raw text boundaries.
//!
//! The JavaScript and CSS code generators print decoded values, so an escaped
//! `<` in the source (for example `"\x3c/script>"`) can become a literal `<` in
//! the output. The HTML tokenizer knows nothing about the embedded language and
//! would then close the element in the middle of a string.
//!
//! The scans in this module allocate only when the content has to change.

use swc_atoms::Atom;
use swc_common::comments::SingleThreadedComments;
use swc_ecma_ast::Regex;
use swc_ecma_visit::VisitMut;

/// An element whose text content is printed without HTML escaping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RawTextElement {
    Script,
    Style,
}

impl RawTextElement {
    pub(crate) fn from_tag_name(tag_name: &str) -> Option<Self> {
        match tag_name {
            "script" => Some(Self::Script),
            "style" => Some(Self::Style),
            _ => None,
        }
    }

    const fn tag_name(self) -> &'static [u8] {
        match self {
            Self::Script => b"script",
            Self::Style => b"style",
        }
    }
}

/// Returns `true` for the characters that end a tag name in the HTML tokenizer.
///
/// `\r` is included because the input stream preprocessor converts it to `\n`.
const fn is_tag_name_terminator(byte: u8) -> bool {
    matches!(byte, b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\x0C' | b'\r')
}

/// Strips `name` from the start of `bytes`, ignoring ASCII case.
fn strip_tag_name<'a>(bytes: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let prefix = bytes.get(..name.len())?;

    prefix
        .eq_ignore_ascii_case(name)
        .then(|| &bytes[name.len()..])
}

/// Checks that `bytes` starts with a complete tag name equal to `name`.
fn starts_with_tag_name(bytes: &[u8], name: &[u8]) -> bool {
    strip_tag_name(bytes, name)
        .and_then(|rest| rest.first())
        .is_some_and(|byte| is_tag_name_terminator(*byte))
}

/// Yields the offset of every `<` that would change the element structure.
///
/// These are:
///
/// - `</name` followed by a tag name terminator, which closes the element.
/// - For `script` only, `<script` followed by a tag name terminator after an
///   unclosed `<!--`. It enters the "script data double escaped" state, in
///   which the real `</script>` does not close the element.
///
/// Reported offsets are assumed to be escaped by the caller, so a reported
/// `<script` does not affect the state for the offsets after it.
fn hazards(text: &str, element: RawTextElement) -> impl Iterator<Item = usize> + '_ {
    let name = element.tag_name();
    // Offset of the last `<!--`, unless a following `-->` is already known.
    let mut comment_start = None;
    // The text before this offset has no `-->` that starts at or after
    // `comment_start`. This keeps the scan linear.
    let mut checked_until = 0;

    text.match_indices('<').filter_map(move |(index, _)| {
        let rest = &text.as_bytes()[index + 1..];

        match rest.first()? {
            b'/' => starts_with_tag_name(&rest[1..], name).then_some(index),
            b'!' if element == RawTextElement::Script && rest.starts_with(b"!--") => {
                comment_start = Some(index);
                checked_until = index + 2;

                None
            }
            b's' | b'S' if element == RawTextElement::Script => {
                let start = comment_start?;

                if !starts_with_tag_name(rest, name) {
                    return None;
                }

                // Skip only `<!` because `<!-->` also closes the comment.
                // Overlap two bytes because `-->` can cross the
                // previous offset.
                let from = checked_until.saturating_sub(2).max(start + 2);

                if text.as_bytes()[from..index]
                    .windows(3)
                    .any(|window| window == b"-->")
                {
                    comment_start = None;

                    return None;
                }

                checked_until = index;

                Some(index)
            }
            _ => None,
        }
    })
}

/// Checks whether `text` would change the structure of its `script` element.
pub(crate) fn has_script_hazard(text: &str) -> bool {
    hazards(text, RawTextElement::Script).next().is_some()
}

/// The kind of a CSS source segment, as far as escaping is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CssSegment {
    /// A string, an unquoted url or a comment. A backslash can be inserted.
    Opaque,
    /// The characters of an identifier, a number or a similar token.
    Name,
    /// Any other single byte.
    Other,
}

/// Returns the offset after the closing `end` byte, skipping escapes.
fn skip_css_until(bytes: &[u8], mut pos: usize, end: u8) -> usize {
    while let Some(&byte) = bytes.get(pos) {
        pos += 1;

        match byte {
            b'\\' => pos += 1,
            _ if byte == end => break,
            // An unescaped line feed ends a (broken) string.
            b'\n' | b'\r' | b'\x0C' if end != b')' => break,
            _ => {}
        }
    }

    pos.min(bytes.len())
}

/// Reads one name and returns its end and whether its decoded value is `url`.
fn read_css_name(bytes: &[u8], mut pos: usize) -> (usize, bool) {
    let mut len = 0;
    let mut is_url = true;

    while let Some(&byte) = bytes.get(pos) {
        let value = match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-' | 0x80.. => {
                pos += 1;

                u32::from(byte)
            }
            b'\\' if !matches!(bytes.get(pos + 1), None | Some(b'\n' | b'\r' | b'\x0C')) => {
                pos += 1;

                let digits = bytes[pos..]
                    .iter()
                    .take(6)
                    .take_while(|byte| byte.is_ascii_hexdigit())
                    .count();

                if digits == 0 {
                    pos += 1;

                    u32::from(bytes[pos - 1])
                } else {
                    let value = bytes[pos..pos + digits].iter().fold(0, |value, byte| {
                        value * 16 + (*byte as char).to_digit(16).unwrap_or(0)
                    });

                    pos += digits;

                    // One whitespace belongs to the escape.
                    if bytes[pos..].starts_with(b"\r\n") {
                        pos += 2;
                    } else if matches!(bytes.get(pos), Some(b' ' | b'\t' | b'\n' | b'\r' | b'\x0C'))
                    {
                        pos += 1;
                    }

                    value
                }
            }
            _ => break,
        };

        is_url &= b"url".get(len).is_some_and(|expected| {
            u8::try_from(value).is_ok_and(|value| value.eq_ignore_ascii_case(expected))
        });
        len += 1;
    }

    (pos, is_url && len == 3)
}

/// Returns the kind and the end of the CSS segment that starts at `start`.
fn next_css_segment(bytes: &[u8], start: usize) -> (CssSegment, usize) {
    match bytes[start] {
        quote @ (b'"' | b'\'') => (CssSegment::Opaque, skip_css_until(bytes, start + 1, quote)),
        b'/' if bytes.get(start + 1) == Some(&b'*') => {
            let content = start + 2;
            let end = bytes[content..]
                .windows(2)
                .position(|window| window == b"*/")
                .map_or(bytes.len(), |index| content + index + 2);

            (CssSegment::Opaque, end)
        }
        _ => {
            let (end, is_url) = read_css_name(bytes, start);

            if end == start {
                return (CssSegment::Other, start + 1);
            }

            // `#url(` and `@url(` are not url tokens.
            let has_prefix = start > 0 && matches!(bytes[start - 1], b'#' | b'@');

            if is_url && !has_prefix && bytes.get(end) == Some(&b'(') {
                let argument = bytes[end + 1..]
                    .iter()
                    .find(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\x0C'));

                // A quoted url is a function with a string argument.
                if !matches!(argument, Some(b'"' | b'\'')) {
                    return (CssSegment::Opaque, skip_css_until(bytes, end + 1, b')'));
                }
            }

            (CssSegment::Name, end)
        }
    }
}

/// Escapes minified CSS so it cannot terminate its containing element.
///
/// In strings, unquoted urls and comments, a backslash after `<` escapes the
/// next character. Neither `/` nor `s` is a hex digit, so the decoded value
/// does not change.
///
/// Elsewhere, `<`, `/` and the name are separate tokens, for example in the
/// value of a custom property. A backslash would merge them into one
/// identifier, so an empty comment is inserted instead.
///
/// A comparison such as `(width < 600px)` is never affected.
pub(crate) fn escape_css(css: String, element: RawTextElement) -> String {
    let mut hazards = hazards(&css, element).peekable();

    if hazards.peek().is_none() {
        drop(hazards);

        return css;
    }

    let bytes = css.as_bytes();
    let mut escaped = String::with_capacity(css.len() + 8);
    let mut last = 0;
    let mut segment = CssSegment::Other;
    let mut segment_end = 0;

    for index in hazards {
        while segment_end <= index {
            (segment, segment_end) = next_css_segment(bytes, segment_end);
        }

        let separator = match segment {
            CssSegment::Opaque => "\\",
            // `\<script` is one identifier, but `\<` ends before the `/`.
            CssSegment::Name if bytes[index + 1] != b'/' => "\\",
            CssSegment::Name | CssSegment::Other => "/**/",
        };

        escaped.push_str(&css[last..=index]);
        escaped.push_str(separator);
        last = index + 1;
    }

    escaped.push_str(&css[last..]);
    escaped
}

/// Rewrites `(?<!--` in regular expressions to `(?<!-\x2d`.
///
/// The `inline_script` option of the code generator escapes the `!` of `<!--`.
/// This would break the syntax of a negative lookbehind that starts with `--`.
/// The rewritten pattern matches the same text in all regular expression modes.
pub(crate) struct LookbehindEscaper;

impl VisitMut for LookbehindEscaper {
    fn visit_mut_regex(&mut self, regex: &mut Regex) {
        if let Some(escaped) = escape_lookbehind(&regex.exp) {
            regex.exp = Atom::from(escaped);
        }
    }
}

/// Escapes one regular expression, or returns `None` if nothing has to change.
fn escape_lookbehind(exp: &str) -> Option<String> {
    const LOOKBEHIND: &[u8] = b"(?<!--";

    if !exp.contains("(?<!--") {
        return None;
    }

    let bytes = exp.as_bytes();
    let mut escaped = String::with_capacity(exp.len() + 3);
    let mut last = 0;
    let mut pos = 0;
    // Classes can be nested only with the `v` flag, which does not allow an
    // unescaped `(` in a class. Thus, the nesting depth is not relevant.
    let mut in_class = false;

    while pos < bytes.len() {
        match bytes[pos] {
            b'\\' => pos += 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            b'(' if !in_class && bytes[pos..].starts_with(LOOKBEHIND) => {
                pos += LOOKBEHIND.len() - 1;
                escaped.push_str(&exp[last..pos]);
                escaped.push_str("\\x2d");
                last = pos + 1;
            }
            _ => {}
        }

        pos += 1;
    }

    if last == 0 {
        return None;
    }

    escaped.push_str(&exp[last..]);

    Some(escaped)
}

/// Escapes the text of one JavaScript comment, or returns `None` when the text
/// is already safe.
fn escape_js_comment(text: &str, escape_start_tag: bool) -> Option<String> {
    // The end of the text counts as a terminator, because the code generator
    // prints a line feed after a line comment.
    let is_tag = |bytes: &[u8], name: &[u8]| {
        strip_tag_name(bytes, name).is_some_and(|rest| {
            rest.first()
                .map_or(true, |byte| is_tag_name_terminator(*byte))
        })
    };
    let mut escaped = String::new();
    let mut last = 0;

    for (index, _) in text.match_indices('<') {
        let rest = &text.as_bytes()[index + 1..];

        if rest.starts_with(b"!--")
            || is_tag(rest, b"/script")
            || (escape_start_tag && is_tag(rest, b"script"))
        {
            if last == 0 {
                escaped.reserve(text.len() + 4);
            }

            escaped.push_str(&text[last..=index]);
            escaped.push('\\');
            last = index + 1;
        }
    }

    if last == 0 {
        return None;
    }

    escaped.push_str(&text[last..]);

    Some(escaped)
}

/// Escapes all JavaScript comments that are preserved in the output.
///
/// The `inline_script` option of the code generator does not cover comments.
/// Set `escape_start_tag` when the script contains `<!--`, because a following
/// `<script` is only a hazard in this case.
pub(crate) fn escape_js_comments(comments: &SingleThreadedComments, escape_start_tag: bool) {
    let (mut leading, mut trailing) = comments.borrow_all_mut();

    for comment in leading.values_mut().chain(trailing.values_mut()).flatten() {
        if let Some(escaped) = escape_js_comment(&comment.text, escape_start_tag) {
            comment.text = Atom::from(escaped);
        }
    }
}

/// Copies comments, because the code generator removes the comments it prints.
/// Returns `None` without allocating when there are no comments.
///
/// Cloning [SingleThreadedComments] itself only clones shared pointers.
pub(crate) fn copy_js_comments(
    comments: &SingleThreadedComments,
) -> Option<SingleThreadedComments> {
    let (leading, trailing) = comments.borrow_all();

    if leading.is_empty() && trailing.is_empty() {
        return None;
    }

    Some(SingleThreadedComments::from_leading_and_trailing(
        std::rc::Rc::new(std::cell::RefCell::new(leading.clone())),
        std::rc::Rc::new(std::cell::RefCell::new(trailing.clone())),
    ))
}
