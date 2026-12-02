import { _ as _ts_add_disposable_resource } from "@swc/helpers/_/_ts_add_disposable_resource";
import { _ as _ts_dispose_resources } from "@swc/helpers/_/_ts_dispose_resources";
// `es2025` preserves ES2025 regex features, while lowering ES2026 `using`
// declarations.
export const duplicateNamedGroups = /(?<y>a)|(?<y>b)/;
export const modifiers = /(?i:a)b/;
export async function run(getResource) {
    const env = {
        stack: [],
        error: void 0,
        hasError: false
    };
    try {
        const a = _ts_add_disposable_resource(env, getResource(), false);
        const b = _ts_add_disposable_resource(env, getResource(), true);
        return [
            a,
            b
        ];
    } catch (e) {
        env.error = e;
        env.hasError = true;
    } finally{
        const result = _ts_dispose_resources(env);
        if (result) await result;
    }
}
