// A script without `toplevel` must not get a new global binding when an IIFE
// with a parameter is inlined.
var calls = 0;
function se() {
    calls++;
    return 3;
}
console.log((function (a) {
    return a + a;
})(se()));
console.log(typeof a, calls);
class K {
    f = (function (b) {
        return b + b;
    })(se());
}
console.log(new K().f, typeof b, calls);
