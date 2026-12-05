// A callback in the superclass expression may refer to the class after the
// class is initialized.
class Base {}

let saved;
function base(cb) {
    saved = cb;
    return Base;
}

function key() {
    return "field";
}

class C extends base(() => C) {
    [key()] = 1;
}

console.log(new C().field);
expect(saved()).toBe(C);
expect(new C().field).toBe(1);

// An eager reference to the class in its heritage throws.
expect(() => {
    class E extends base(E) {
        [key()] = 3;
    }
}).toThrow(ReferenceError);
