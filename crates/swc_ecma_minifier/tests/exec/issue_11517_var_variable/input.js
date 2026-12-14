
function compute(n) {
  if (n === 1) {
    var x = 'first';
    return x;
  }
  if (n === 2) {
    var x = 'second';
    return x;
  }
  return 'other';
}

console.log(compute(1));
console.log(compute(2));
console.log(compute(3));
