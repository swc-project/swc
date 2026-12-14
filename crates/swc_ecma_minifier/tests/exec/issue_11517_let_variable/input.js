
function process(x) {
  if (x === 'foo') {
    let val = 100;
    return val + 1;
  }
  if (x === 'bar') {
    let val = 200;
    return val + 1;
  }
  return 0;
}

console.log(process('foo'));
console.log(process('bar'));
console.log(process('baz'));
