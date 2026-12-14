
function test(x) {
  if (x === 'A') {
    const msg = 'same';
    return msg;
  }
  if (x === 'B') {
    const msg = 'same';
    return msg;
  }
  return 'default';
}

console.log(test('A'));
console.log(test('B'));
console.log(test('C'));
