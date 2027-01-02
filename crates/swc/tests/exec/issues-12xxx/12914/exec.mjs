let a, b;

function unpack(pairs) {
    for ([a, b] of pairs) {
        console.log(a, b);
    }

    for ({ a, b } of [{ a: 3, b: 4 }]) {
        console.log(a, b);
    }

    for ([a, b] in { xy: 0 }) {
        console.log(a, b);
    }
}

unpack([[1, 2]]);
console.log(a, b);
