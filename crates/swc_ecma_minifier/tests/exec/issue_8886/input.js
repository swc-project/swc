const bar = ((v) => v)(1);
const foo = ((v) => v)(2);

console.log(eval(bar));
console.log(eval(foo));