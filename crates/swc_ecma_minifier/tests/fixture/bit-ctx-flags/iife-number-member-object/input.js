// A number returned by an IIFE can be inlined into the object of a member
// expression.
console.log((() => 1)().toFixed(1));
console.log((function () {
    return 2;
})().toString());
console.log((() => -0)().toLocaleString());
console.log((() => 3)()["toFixed"](2));
