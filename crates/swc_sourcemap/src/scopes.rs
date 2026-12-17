//! Structured representation of the ECMA-426 `scopes` field.
//!
//! See <https://github.com/tc39/ecma426/blob/main/proposals/scopes.md>.
//!
//! [`Scopes`] describes the scope information of a source map with indices
//! into the `sources` of the source map and plain strings for names. Pass it
//! to [`SourceMapBuilder::set_scopes`](crate::SourceMapBuilder::set_scopes):
//! the builder adds every referenced string to `names` and encodes the field
//! when it creates the source map. Thus, callers do not have to keep `names`
//! or `sources` in sync with the scope information by hand.

use bytes_str::BytesStr;

/// A zero-based line and column.
///
/// For original scopes, the position is in the original source. For generated
/// ranges, the position is in the generated code. Columns use the same unit as
/// the columns of the mappings (UTF-16 code units).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScopePosition {
    pub line: u32,
    pub column: u32,
}

impl ScopePosition {
    /// Creates a new position.
    pub const fn new(line: u32, column: u32) -> Self {
        Self { line, column }
    }
}

/// A scope in an original source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OriginalScope {
    pub start: ScopePosition,
    pub end: ScopePosition,
    /// The name of the scope, for example the name of a function.
    pub name: Option<BytesStr>,
    /// The kind of the scope, for example `function` or `block`.
    pub kind: Option<BytesStr>,
    /// Whether the scope is a stack frame (for example a function body).
    pub is_stack_frame: bool,
    /// The variables that the scope declares.
    pub variables: Vec<BytesStr>,
    pub children: Vec<OriginalScope>,
}

/// A range in the generated code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GeneratedRange {
    pub start: ScopePosition,
    pub end: ScopePosition,
    pub is_stack_frame: bool,
    pub is_hidden: bool,
    /// The original scope that this range belongs to.
    ///
    /// This is the index of the original scope in a pre-order traversal of
    /// all original scope trees, in the order of [`Scopes::original`]. Use
    /// [`Scopes::original_scope_count`] to get the number of original scopes.
    pub definition: Option<u32>,
    /// The value of each variable of the [`definition`](Self::definition)
    /// scope in this range, in the same order as
    /// [`OriginalScope::variables`]. `None` means that the variable is not
    /// available in this range.
    ///
    /// Must be empty when [`definition`](Self::definition) is `None`.
    pub bindings: Vec<Option<BytesStr>>,
    pub children: Vec<GeneratedRange>,
}

/// Scope information of a source map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scopes {
    /// The original scope tree of each source, indexed by the source ID.
    ///
    /// This can be shorter than the `sources` of the source map. A missing
    /// entry means that the source has no scope information.
    pub original: Vec<Option<OriginalScope>>,
    /// The top-level generated ranges.
    pub generated: Vec<GeneratedRange>,
}

impl Scopes {
    /// Returns `true` if there is no original scope and no generated range.
    pub fn is_empty(&self) -> bool {
        self.generated.is_empty() && self.original.iter().all(Option::is_none)
    }

    /// Returns the number of original scopes in all sources.
    pub fn original_scope_count(&self) -> usize {
        fn count(scope: &OriginalScope) -> usize {
            1 + scope.children.iter().map(count).sum::<usize>()
        }

        self.original.iter().flatten().map(count).sum()
    }

    /// Checks the references between generated ranges and original scopes.
    ///
    /// # Panics
    ///
    /// Panics if a generated range refers to an original scope that does not
    /// exist, or if its bindings do not match the variables of that scope.
    pub(crate) fn validate(&self) {
        fn collect<'a>(scope: &'a OriginalScope, out: &mut Vec<&'a OriginalScope>) {
            out.push(scope);
            for child in &scope.children {
                collect(child, out);
            }
        }

        fn check(range: &GeneratedRange, definitions: &[&OriginalScope]) {
            match range.definition {
                Some(definition) => {
                    let scope = definitions.get(definition as usize).unwrap_or_else(|| {
                        panic!(
                            "generated range refers to original scope {definition}, but there are \
                             only {} original scopes",
                            definitions.len()
                        )
                    });
                    assert!(
                        range.bindings.is_empty() || range.bindings.len() == scope.variables.len(),
                        "generated range has {} bindings, but original scope {definition} has {} \
                         variables",
                        range.bindings.len(),
                        scope.variables.len()
                    );
                }
                None => assert!(
                    range.bindings.is_empty(),
                    "generated range without an original scope must not have bindings"
                ),
            }

            for child in &range.children {
                check(child, definitions);
            }
        }

        let mut definitions = Vec::new();
        for scope in self.original.iter().flatten() {
            collect(scope, &mut definitions);
        }
        for range in &self.generated {
            check(range, &definitions);
        }
    }

    /// Encodes the scope information as the value of the `scopes` field.
    ///
    /// `source_count` is the number of `sources` of the source map.
    /// `name_id` returns the index of a string in the `names` of the source
    /// map, and adds the string to `names` if needed.
    ///
    /// Returns `None` if there is nothing to encode.
    pub(crate) fn encode(
        &self,
        source_count: usize,
        mut name_id: impl FnMut(&BytesStr) -> u32,
    ) -> Option<String> {
        debug_assert!(self.original.len() <= source_count);

        let mut out = String::new();

        let has_original_scopes = self.original.iter().any(Option::is_some);
        if has_original_scopes {
            let mut names = OriginalNameState::default();
            for source_idx in 0..source_count {
                if source_idx > 0 {
                    out.push(',');
                }
                if let Some(Some(scope)) = self.original.get(source_idx) {
                    let mut pos = ScopePosition::default();
                    let mut first = true;
                    encode_original_scope(
                        scope,
                        &mut name_id,
                        &mut names,
                        &mut pos,
                        &mut first,
                        &mut out,
                    );
                }
            }
        }

        if !self.generated.is_empty() {
            if has_original_scopes {
                out.push(',');
            }
            let mut state = GeneratedState::default();
            let mut first = true;
            for range in &self.generated {
                encode_generated_range(range, &mut name_id, &mut state, &mut first, &mut out);
            }
        }

        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }
}

/// Item tags of the `scopes` encoding.
mod tag {
    pub const ORIGINAL_SCOPE_START: u64 = 0x1;
    pub const ORIGINAL_SCOPE_END: u64 = 0x2;
    pub const ORIGINAL_SCOPE_VARIABLES: u64 = 0x3;
    pub const GENERATED_RANGE_START: u64 = 0x4;
    pub const GENERATED_RANGE_END: u64 = 0x5;
    pub const GENERATED_RANGE_BINDINGS: u64 = 0x6;
}

/// Flags of an original scope start item.
mod original_flag {
    pub const HAS_NAME: u64 = 0x1;
    pub const HAS_KIND: u64 = 0x2;
    pub const IS_STACK_FRAME: u64 = 0x4;
}

/// Flags of a generated range start item.
mod generated_flag {
    pub const HAS_LINE: u64 = 0x1;
    pub const HAS_DEFINITION: u64 = 0x2;
    pub const IS_STACK_FRAME: u64 = 0x4;
    pub const IS_HIDDEN: u64 = 0x8;
}

/// Name indices are relative to the previous value of the same field, across
/// all sources.
#[derive(Default)]
struct OriginalNameState {
    prev_name: i64,
    prev_kind: i64,
    prev_variable: i64,
}

#[derive(Default)]
struct GeneratedState {
    prev: ScopePosition,
    prev_definition: i64,
}

/// Starts a new item.
#[inline]
fn start_item(first: &mut bool, out: &mut String) {
    if !*first {
        out.push(',');
    }
    *first = false;
}

fn encode_original_scope(
    scope: &OriginalScope,
    name_id: &mut impl FnMut(&BytesStr) -> u32,
    names: &mut OriginalNameState,
    pos: &mut ScopePosition,
    first: &mut bool,
    out: &mut String,
) {
    let name_idx = scope.name.as_ref().map(|name| i64::from(name_id(name)));
    let kind_idx = scope.kind.as_ref().map(|kind| i64::from(name_id(kind)));

    let mut flags = 0;
    if name_idx.is_some() {
        flags |= original_flag::HAS_NAME;
    }
    if kind_idx.is_some() {
        flags |= original_flag::HAS_KIND;
    }
    if scope.is_stack_frame {
        flags |= original_flag::IS_STACK_FRAME;
    }

    let line_delta = scope.start.line.saturating_sub(pos.line);
    let column = if line_delta == 0 {
        scope.start.column.saturating_sub(pos.column)
    } else {
        scope.start.column
    };

    start_item(first, out);
    encode_unsigned(out, tag::ORIGINAL_SCOPE_START);
    encode_unsigned(out, flags);
    encode_unsigned(out, line_delta.into());
    encode_unsigned(out, column.into());
    if let Some(name_idx) = name_idx {
        encode_signed(out, name_idx - names.prev_name);
        names.prev_name = name_idx;
    }
    if let Some(kind_idx) = kind_idx {
        encode_signed(out, kind_idx - names.prev_kind);
        names.prev_kind = kind_idx;
    }
    *pos = scope.start;

    if !scope.variables.is_empty() {
        start_item(first, out);
        encode_unsigned(out, tag::ORIGINAL_SCOPE_VARIABLES);
        for variable in &scope.variables {
            let idx = i64::from(name_id(variable));
            encode_signed(out, idx - names.prev_variable);
            names.prev_variable = idx;
        }
    }

    for child in &scope.children {
        encode_original_scope(child, name_id, names, pos, first, out);
    }

    let line_delta = scope.end.line.saturating_sub(pos.line);
    let column = if line_delta == 0 {
        scope.end.column.saturating_sub(pos.column)
    } else {
        scope.end.column
    };
    start_item(first, out);
    encode_unsigned(out, tag::ORIGINAL_SCOPE_END);
    encode_unsigned(out, line_delta.into());
    encode_unsigned(out, column.into());
    *pos = scope.end;
}

fn encode_generated_range(
    range: &GeneratedRange,
    name_id: &mut impl FnMut(&BytesStr) -> u32,
    state: &mut GeneratedState,
    first: &mut bool,
    out: &mut String,
) {
    let line_delta = range.start.line.saturating_sub(state.prev.line);
    let has_line = line_delta != 0;

    let mut flags = 0;
    if has_line {
        flags |= generated_flag::HAS_LINE;
    }
    if range.definition.is_some() {
        flags |= generated_flag::HAS_DEFINITION;
    }
    if range.is_stack_frame {
        flags |= generated_flag::IS_STACK_FRAME;
    }
    if range.is_hidden {
        flags |= generated_flag::IS_HIDDEN;
    }

    start_item(first, out);
    encode_unsigned(out, tag::GENERATED_RANGE_START);
    encode_unsigned(out, flags);
    if has_line {
        encode_unsigned(out, line_delta.into());
        encode_unsigned(out, range.start.column.into());
    } else {
        encode_unsigned(
            out,
            range.start.column.saturating_sub(state.prev.column).into(),
        );
    }
    if let Some(definition) = range.definition {
        let definition = i64::from(definition);
        encode_signed(out, definition - state.prev_definition);
        state.prev_definition = definition;
    }
    state.prev = range.start;

    if !range.bindings.is_empty() {
        start_item(first, out);
        encode_unsigned(out, tag::GENERATED_RANGE_BINDINGS);
        for binding in &range.bindings {
            let value = match binding {
                Some(binding) => u64::from(name_id(binding)) + 1,
                None => 0,
            };
            encode_unsigned(out, value);
        }
    }

    for child in &range.children {
        encode_generated_range(child, name_id, state, first, out);
    }

    let line_delta = range.end.line.saturating_sub(state.prev.line);
    start_item(first, out);
    encode_unsigned(out, tag::GENERATED_RANGE_END);
    if line_delta == 0 {
        encode_unsigned(
            out,
            range.end.column.saturating_sub(state.prev.column).into(),
        );
    } else {
        encode_unsigned(out, line_delta.into());
        encode_unsigned(out, range.end.column.into());
    }
    state.prev = range.end;
}

/// Writes an unsigned base64 VLQ value (without a sign bit).
fn encode_unsigned(out: &mut String, mut value: u64) {
    const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    loop {
        let mut digit = (value & 0b1_1111) as u8;
        value >>= 5;
        if value != 0 {
            digit |= 0b10_0000;
        }
        out.push(BASE64[digit as usize] as char);
        if value == 0 {
            break;
        }
    }
}

/// Writes a signed base64 VLQ value.
#[inline]
fn encode_signed(out: &mut String, value: i64) {
    encode_unsigned(out, (value.unsigned_abs() << 1) | u64::from(value < 0));
}
