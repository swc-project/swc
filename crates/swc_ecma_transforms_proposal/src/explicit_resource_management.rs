use swc_ecma_ast::Pass;

pub fn explicit_resource_management() -> impl Pass {
    swc_ecma_transformer::es2026_explicit_resource_management()
}
