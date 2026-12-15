
function findLabel(arr) {
  let found = 'none';
  for (let i = 0; i < arr.length; i++) {
    if (arr[i] === 'x') {
      const label = 'found x';
      found = label;
      break;
    }
    if (arr[i] === 'y') {
      const label = 'found y';
      found = label;
      break;
    }
  }
  return found;
}

console.log(findLabel(['a', 'b', 'x', 'y']));
console.log(findLabel(['a', 'y', 'x']));
console.log(findLabel(['a', 'b', 'c']));
