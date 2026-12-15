
const a = new Map();
a.set('foo', 1);
const b = new Map();
b.set('bar', 2);
const c = new Map();
c.set('baz', 3);

console.log(a.get('foo'));
console.log(b.get('bar'));
console.log(c.get('baz'));
console.log(a instanceof Map);
console.log(b instanceof Map);
