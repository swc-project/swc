function f() {
    const R = { a: 1, "\n": 2 };
    return [R.a, R["\n"]];
}
console.log(f());
