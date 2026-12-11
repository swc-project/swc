(() => {
    "use strict";
    // `Object.assign` keeps the values opaque, so that the reads of the
    // variables are not replaced with constants.
    const make = (name) => Object.assign({}, { name });
    const lazy = (value) => () => value.name;

    // `a` is read outside of the unused initializer.
    let a;
    const unusedA = ((a = make("a")), () => a.name);
    console.log(a.name);

    // `b` is read by another function.
    let b;
    const unusedB = ((b = make("b")), () => b.name);
    const getB = () => b;
    console.log(getB().name);

    // `c` is read by a side effect that is kept.
    let c;
    const unusedC = ((c = make("c")), console.log(c.name), () => c);

    // The only reads of `d` are in the dropped part.
    let d;
    const unusedD = ((d = make("d")), () => d.name);

    const unusedE = lazy(make("e"));

    console.log("done");
})();
