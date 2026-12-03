class A {
    #x = 1;
    #m() {}
    get #g() {
        return 1;
    }
    static #s = 1;
    static #sm() {}

    static hasX(v) {
        return #x in v;
    }
    static hasM(v) {
        return #m in v;
    }
    static hasG(v) {
        return #g in v;
    }
    static hasS(v) {
        return #s in v;
    }
    static hasSm(v) {
        return #sm in v;
    }
}

class B extends A {}

const a = new A();
const b = new B();
const o = {};

console.log(A.hasX(a), A.hasX(b), A.hasX(o));
console.log(A.hasM(a), A.hasM(b), A.hasM(o));
console.log(A.hasG(a), A.hasG(b), A.hasG(o));
console.log(A.hasS(A), A.hasS(B), A.hasS(a));
console.log(A.hasSm(A), A.hasSm(B), A.hasSm(a));

// A local binding named `Object` must not capture the generated check.
class C {
    #x = 1;

    static has(Object, v) {
        return #x in v;
    }
}

console.log(C.has(null, new C()), C.has(null, {}));
