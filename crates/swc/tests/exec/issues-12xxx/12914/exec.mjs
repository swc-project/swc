let a, b;
function pairs(d) {
    for ([a, b] of d) {
        console.log(a, b);
    }
}
pairs([[1, 2], [3, 4]]);

let k, v;
function entries(d) {
    for ({ k, v } of d) {
        console.log(k, v);
    }
}
entries([{ k: "x", v: 1 }]);

let first, second;
function keys(o) {
    for ([first, second] in o) {
        console.log(first, second);
    }
}
keys({ ab: 1 });
