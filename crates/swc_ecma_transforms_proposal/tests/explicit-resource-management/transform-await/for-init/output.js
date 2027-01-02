async function f() {
    {
        const env = {
            stack: [],
            error: void 0,
            hasError: false
        };
        try {
            const x = _ts_add_disposable_resource(env, a, true), y = _ts_add_disposable_resource(env, b, true);
            for(; x.ok; x.next()){
                doSomethingWith(x, y);
            }
        } catch (e) {
            env.error = e;
            env.hasError = true;
        } finally{
            const result = _ts_dispose_resources(env);
            if (result) await result;
        }
    }
}
