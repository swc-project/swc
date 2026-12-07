// Exported bindings must keep their names, constness, and parameters.
export function fn(a, b, c) {
    return c;
}
export default function dflt(x, y) {
    return y;
}
export class K {
    m(a, b) {
        return b;
    }
}
export const obj = { a: 1, b: 2 };
export const used = 1;
export let { p, q } = { p: 1, q: 2 };
const local = { a: 1 };
console.log(fn.length, dflt.length, K.prototype.m.length, obj.a, used, local.a);
