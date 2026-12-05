// A static initializer that reads a static private field that is declared
// later throws `TypeError`, also when the class is in a loop.
const results = [];
for (let i = 0; i < 2; i++) {
    class C {
        static value = C.read();
        static #x = i;
        static read() {
            try {
                return C.#x;
            } catch (e) {
                if (e instanceof TypeError) return "not initialized";
                throw e;
            }
        }
    }
    results.push([C.value, C.read()]);
}

console.log(JSON.stringify(results));
expect(results).toEqual([
    ["not initialized", 0],
    ["not initialized", 1],
]);
