
const _Map = "not a map";

const a = new Map();
a.set('foo', 1);
const b = new Map();
b.set('bar', 2);

console.log(_Map);
console.log(a.get('foo'));
console.log(b.get('bar'));
console.log(a instanceof Map);
