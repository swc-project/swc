
const proto = { poisoned: true };
const out = { ...{ __proto__: proto } };

console.log(Object.getPrototypeOf(out) === Object.prototype);
console.log(out.poisoned);
