//! Detects functions whose calls have no side effects.
//!
//! The usage analyzer marks such a function with `PURE_FN`. The optimizer
//! then drops a call to it when the return value is unused, and keeps only
//! the side effects of the arguments.
//!
//! Bundlers emit lazy initializer helpers of this kind. For example, the
//! `__esm` helper of esbuild only creates a closure:
//!
//! ```js
//! var __esm = (fn, res) => function __init() {
//!     return fn && (res = (0, fn[__getOwnPropNames(fn)[0]])(fn = 0)), res;
//! };
//! var init_offline = __esm({ "offline.js"() { payload = "..."; } });
//! ```
//!
//! A call such as `__esm({ ... })` runs nothing in its argument. If the
//! initializer is unused, the call and the payload in its argument can be
//! dropped.

use swc_ecma_ast::*;

/// Returns `true` if a call to `function` has no side effects, for any
/// arguments.
///
/// `async` functions and generators are also accepted. A call to an `async`
/// function with this body only creates a resolved promise, and a call to a
/// generator does not run its body.
///
/// The body must be empty or only return an expression that
/// [is_pure_return_value] accepts. Each parameter must be a plain identifier
/// or a rest element of a plain identifier, so that binding the arguments
/// runs no code.
pub(super) fn is_pure_function(function: &Function) -> bool {
    if !function.params.iter().all(|p| is_simple_param(&p.pat)) {
        return false;
    }

    match &function.body {
        Some(body) => is_pure_block(body),
        None => false,
    }
}

/// Returns `true` if `e` is a function or an arrow function, and a call to it
/// has no side effects. See [is_pure_function].
pub(super) fn is_pure_fn_expr(e: &Expr) -> bool {
    match e {
        Expr::Fn(f) => is_pure_function(&f.function),
        Expr::Arrow(arrow) => {
            if !arrow.params.iter().all(is_simple_param) {
                return false;
            }

            match &*arrow.body {
                ArrowFunctionBody::FunctionBody(body) => is_pure_block(body),
                ArrowFunctionBody::Expr(e) => is_pure_return_value(e),
            }
        }
        Expr::Paren(p) => is_pure_fn_expr(&p.expr),
        _ => false,
    }
}

fn is_simple_param(pat: &Pat) -> bool {
    match pat {
        Pat::Ident(..) => true,
        Pat::Rest(rest) => matches!(&*rest.arg, Pat::Ident(..)),
        _ => false,
    }
}

/// Accepts an empty block, or a block that has only `return;` or
/// `return <pure value>;`.
fn is_pure_block(body: &FunctionBody) -> bool {
    match &*body.stmts {
        [] => true,
        [Stmt::Return(ReturnStmt { arg, .. })] => match arg {
            Some(arg) => is_pure_return_value(arg),
            None => true,
        },
        _ => false,
    }
}

/// Returns `true` if evaluating `e` has no side effects and does not throw.
///
/// This accepts only function and arrow expressions, because creating a
/// closure runs none of its code. Literals are also accepted. Identifiers are
/// not accepted, because reading an undeclared global can throw.
fn is_pure_return_value(e: &Expr) -> bool {
    match e {
        Expr::Fn(..) | Expr::Arrow(..) => true,
        Expr::Lit(..) => true,
        Expr::Paren(p) => is_pure_return_value(&p.expr),
        _ => false,
    }
}
