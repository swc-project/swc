(() => {
    "use strict";
    const lazy = (fn) => () => fn;
    const make = (name) => Object.assign({}, { name });

    // `b` is an alias of `x`. The optimizer can copy `x` into the dropped
    // initializer and into the `console.log` call, so `x` must stay.
    const x = make("alias");
    const b = x;
    const unusedB = lazy(() => b.name);
    console.log(b.name);

    // An initializer with a side effect stays.
    const effect = (console.log("effect"), make("effect"));
    const unusedEffect = lazy(() => effect);

    // `kept` is also read outside of the dropped initializer.
    const kept = lazy(() => console.log("kept"));
    const unusedKept = lazy(() => kept);
    kept()();

    // A chain of lazy initializers whose only reads are in dropped
    // initializers.
    const a1 = lazy(() => console.log("never"));
    const a2 = lazy(() => a1()());
    const a3 = lazy(() => a2()());

    // `reassigned` is assigned again, so it stays.
    let reassigned = lazy(() => console.log("reassigned"));
    const unusedReassigned = lazy(() => reassigned);
    reassigned = lazy(() => console.log("reassigned 2"));
    reassigned()();

    console.log("done");
})();
