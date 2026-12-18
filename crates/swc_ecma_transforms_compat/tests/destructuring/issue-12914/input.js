let a, b;
function f(d) {
    for ([a, b] of d) {
        g(a);
    }
    for ({ a, b } in d) {
        g(b);
    }
}
