// Each evaluation of a class creates new private names. Instances created in
// an earlier iteration must stay readable by their own class.
const items = [];
for (let i = 0; i < 2; i++) {
    class Item {
        #value = i;
        static #count = i * 10;
        #method() {
            return this.#value;
        }
        get() {
            return this.#value;
        }
        call() {
            return this.#method();
        }
        static count() {
            return Item.#count;
        }
        static has(obj) {
            return #value in obj;
        }
    }
    items.push(new Item());
}

const values = items.map((item) => item.get());
console.log(values.join(","));
expect(values).toEqual([0, 1]);
expect(items.map((item) => item.call())).toEqual([0, 1]);
expect(items.map((item) => item.constructor.count())).toEqual([0, 10]);
expect(items[0].constructor.has(items[1])).toBe(false);
expect(items[1].constructor.has(items[1])).toBe(true);
expect(() => items[0].constructor.prototype.get.call(items[1])).toThrow(TypeError);

// Class expressions, static private methods, and loop bodies without a block.
const exprs = [];
for (const n of [1, 2])
    exprs.push(
        class {
            #n = n;
            static #s = n * 100;
            static #sm() {
                return this.#s;
            }
            get() {
                return this.#n;
            }
            static s() {
                return this.#sm();
            }
        }
    );
expect(exprs.map((K) => new K().get())).toEqual([1, 2]);
expect(exprs.map((K) => K.s())).toEqual([100, 200]);

const named = [];
let w = 0;
while (w < 2) {
    const v = w++;
    named.push(
        class Named {
            static #v = v;
            static #read() {
                return Named.#v;
            }
            static read() {
                return Named.#read();
            }
        }
    );
}
expect(named.map((K) => K.read())).toEqual([0, 1]);

class Base {
    static value() {
        return "base";
    }
}
const supers = [];
let d = 0;
do {
    supers.push(
        class extends (d === 0 ? Base : class extends Base {
            static value() {
                return "derived";
            }
        }) {
            static f = () => super.value();
        }
    );
} while (++d < 2);
expect(supers.map((K) => K.f())).toEqual(["base", "derived"]);
