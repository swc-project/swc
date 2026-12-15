
function test(type) {
  if (type === 'A') {
    const msg = 'Message A';
    return msg;
  }
  if (type === 'B') {
    const msg = 'Message B';
    return msg;
  }
  return 'Default';
}

console.log(test('A'));
console.log(test('B'));
console.log(test('C'));
