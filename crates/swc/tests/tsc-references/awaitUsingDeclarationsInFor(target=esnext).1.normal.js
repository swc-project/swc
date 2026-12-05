//// [awaitUsingDeclarationsInFor.ts]
import { _ as _ts_add_disposable_resource } from "@swc/helpers/_/_ts_add_disposable_resource";
import { _ as _ts_dispose_resources } from "@swc/helpers/_/_ts_dispose_resources";
async function main() {
    {
        const env = {
            stack: [],
            error: void 0,
            hasError: false
        };
        try {
            const d1 = _ts_add_disposable_resource(env, {
                [Symbol.dispose] () {}
            }, true), d2 = _ts_add_disposable_resource(env, {
                async [Symbol.asyncDispose] () {}
            }, true), d3 = _ts_add_disposable_resource(env, null, true), d4 = _ts_add_disposable_resource(env, undefined, true);
            for(;;){}
        } catch (e) {
            env.error = e;
            env.hasError = true;
        } finally{
            const result = _ts_dispose_resources(env);
            if (result) await result;
        }
    }
}
