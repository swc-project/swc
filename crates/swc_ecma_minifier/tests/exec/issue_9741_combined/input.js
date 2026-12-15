
const a = new Map();
const b = new Map();
const c = new Map();

const obj1 = {};
Object.assign(obj1, {});
const obj2 = {};
Object.assign(obj2, {});
Object.assign(obj2, obj1);

console.log(a instanceof Map);
console.log(b instanceof Map);
console.log(c instanceof Map);
console.log(typeof obj1);
console.log(typeof obj2);
