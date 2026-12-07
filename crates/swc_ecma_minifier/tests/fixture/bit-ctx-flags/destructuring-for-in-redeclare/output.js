// A `for (var k in ...)` that redeclares one binding of a destructuring
// pattern must not keep the other unused bindings of the pattern.
function f(o) {
    var [k, , ] = [
        "ignored",
        1
    ];
    for(var k in o)console.log(k);
}
function g(o) {
    for(var [a, b] in o)console.log(a, b);
    for (var c of [
        [
            1,
            2
        ]
    ])console.log(c);
}
f({
    x: 1
}), g({
    xy: 1
});
