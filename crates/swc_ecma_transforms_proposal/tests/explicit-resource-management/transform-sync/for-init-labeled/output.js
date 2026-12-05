{
    const env = {
        stack: [],
        error: void 0,
        hasError: false
    };
    try {
        const x = _ts_add_disposable_resource(env, a, false);
        outer: inner: for(; x.ok; x.next()){
            if (x.skip) continue outer;
            if (x.done) break inner;
            doSomethingWith(x);
        }
    } catch (e) {
        env.error = e;
        env.hasError = true;
    } finally{
        _ts_dispose_resources(env);
    }
}
