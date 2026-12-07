// A script without `toplevel` must not get a new global binding when an IIFE
// with a parameter is inlined.
var calls = 0;
function se() {
    return calls++, 3;
}
console.log(function(a1) {
    return a1 + a1;
}(se())), console.log(typeof a, calls);
class K {
    f = (function(b1) {
        return b1 + b1;
    })(se());
}
console.log(new K().f, typeof b, calls);
