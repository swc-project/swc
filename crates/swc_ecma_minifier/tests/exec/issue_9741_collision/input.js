
const _Object_assign = [];
_Object_assign.push(1);
_Object_assign.push(2);
_Object_assign.push(3);

const a = {};
Object.assign(a, {});
const b = {};
Object.assign(b, {});
Object.assign(b, a);

console.log(_Object_assign.length);
console.log(_Object_assign[0]);
console.log(Array.isArray(_Object_assign));
