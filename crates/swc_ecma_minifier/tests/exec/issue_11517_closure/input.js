
function createHandler(type) {
  if (type === 'A') {
    const prefix = 'handler-a:';
    return (x) => prefix + x;
  }
  if (type === 'B') {
    const prefix = 'handler-b:';
    return (x) => prefix + x;
  }
  return (x) => 'default:' + x;
}

const hA = createHandler('A');
const hB = createHandler('B');
const hC = createHandler('C');

console.log(hA('test'));
console.log(hB('test'));
console.log(hC('test'));
