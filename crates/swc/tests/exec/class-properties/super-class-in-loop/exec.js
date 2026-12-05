// A class in a loop with a non-trivial superclass, a hoisted computed key, and
// a static field.
class Base {}

function base() {
    return Base;
}

function key() {
    return "field";
}

const classes = [];
for (let i = 0; i < 2; i++) {
    class C extends base() {
        [key()] = i;
        static value = i * 2;
    }
    classes.push(C);
}

console.log(classes.map((C) => new C().field).join(","));
expect(classes.map((C) => new C().field)).toEqual([0, 1]);
expect(classes.map((C) => C.value)).toEqual([0, 2]);
expect(classes[0]).not.toBe(classes[1]);
