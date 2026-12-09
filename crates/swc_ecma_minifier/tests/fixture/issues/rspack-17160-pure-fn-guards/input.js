(() => {
    "use strict";
    const log = (name) => () => console.log(name);

    // A call above the initializer of `var` throws, so it must stay.
    try {
        early();
    } catch (e) {
        console.log("early", e instanceof TypeError);
    }
    var early = (fn) => function () {
        return fn;
    };

    // A default parameter runs code when the argument is `undefined`.
    const withDefault = (fn = log("default")()) => () => fn;
    withDefault();

    // Destructuring can throw.
    const destructure = ({ fn }) => () => fn;
    try {
        destructure();
    } catch (e) {
        console.log("destructure", e instanceof TypeError);
    }

    // The function is reassigned, so the call is not known to be pure.
    let reassigned = (fn) => () => fn;
    reassigned = (fn) => (fn(), () => fn);
    reassigned(log("reassigned"));

    // The body has a statement other than `return`.
    const sideEffect = (fn) => {
        fn();
        return () => fn;
    };
    sideEffect(log("side effect"));

    // The arguments still run.
    const pure = (fn) => () => fn;
    pure(log("argument")());

    // A pure call whose result is used.
    const factory = (value) => () => value;
    console.log(factory("used")());
})();
