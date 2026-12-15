
function _Object_assign(a, b) {
    return a + b;
}
console.log(_Object_assign(4, 2));

const a = {};
Object.assign(a, { x: 1 });
const b = {};
Object.assign(b, { y: 2 });
console.log(a.x);
console.log(b.y);
