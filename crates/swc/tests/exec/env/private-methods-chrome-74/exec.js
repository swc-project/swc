class FieldsOnly {
    a = 1;
    #b = 2;
    static #c = 3;
    sum() {
        return this.a + this.#b + FieldsOnly.#c;
    }
}
expect(new FieldsOnly().sum()).toBe(6);

class Base {
    baseVal = 10;
}

class WithPrivateMethod extends Base {
    a = this.#m();
    #b = this.#m() + 1;
    static s = WithPrivateMethod.#sm();

    #m() {
        return this.baseVal;
    }

    static #sm() {
        return 42;
    }

    get #g() {
        return this.#b;
    }

    set #g(v) {
        this.#b = v;
    }

    run() {
        this.#g = this.#g + 5;
        return this.a + this.#g + (#m in this ? 1 : 0);
    }
}
expect(WithPrivateMethod.s).toBe(42);
expect(new WithPrivateMethod().run()).toBe(27);

// Nested class accessing outer private fields and shadowing a private name
class NativeOuter {
    #outerField = 10;
    #shadowed = 100;

    makeInner() {
        return class LoweredInner {
            #shadowed = 200;
            #innerMethod() {
                return this.#shadowed;
            }
            read(outer) {
                return (
                    outer.#outerField +
                    this.#innerMethod() +
                    (#innerMethod in this ? 2 : 0)
                );
            }
        };
    }

    hasOuterField(obj) {
        return #outerField in obj;
    }

    getShadowed() {
        return this.#shadowed;
    }
}
const nativeOuter = new NativeOuter();
const LoweredInner = nativeOuter.makeInner();
expect(new LoweredInner().read(nativeOuter)).toBe(212);
expect(nativeOuter.hasOuterField(nativeOuter)).toBe(true);
expect(nativeOuter.hasOuterField({})).toBe(false);
expect(nativeOuter.getShadowed()).toBe(100);

// Nested class accessing outer private methods, extends clause, and shadowing
class LoweredOuter {
    #outerMethod() {
        return 10;
    }
    #shadowed() {
        return 100;
    }
    #getBase() {
        return class {
            inherited = 7;
        };
    }

    makeInner(getOuter) {
        return class NativeInner extends this.#getBase() {
            #innerField = 20;
            #shadowed = 200;
            fromOuter = getOuter().#outerMethod();
            read(outer) {
                return (
                    this.inherited +
                    this.#innerField +
                    this.#shadowed +
                    this.fromOuter +
                    outer.#outerMethod() +
                    (#innerField in this ? 1 : 0) +
                    (#outerMethod in outer ? 2 : 0)
                );
            }
        };
    }

    callShadowed() {
        return this.#shadowed();
    }
}
const loweredOuter = new LoweredOuter();
const NativeInner = loweredOuter.makeInner(() => loweredOuter);
expect(new NativeInner().read(loweredOuter)).toBe(250);
expect(loweredOuter.callShadowed()).toBe(100);
console.log("ok");
