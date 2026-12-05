// A computed key that checks a private name of the class runs after the
// storage of the private name is initialized, also when the class is in a loop.
const obj = {};
const names = [];
for (let i = 0; i < 2; i++) {
    class C {
        [#x in obj]() {
            return i;
        }
        #x = i;
    }
    names.push(Object.getOwnPropertyNames(C.prototype).sort().join(","));
}

console.log(names.join(";"));
expect(names).toEqual(["constructor,false", "constructor,false"]);
