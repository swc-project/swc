
function sumWithLabels(arr) {
  let result = [];
  for (let i = 0; i < arr.length; i++) {
    const val = arr[i];
    if (val === 1) {
      const label = 'one';
      result.push(label);
      continue;
    }
    if (val === 2) {
      const label = 'two';
      result.push(label);
      continue;
    }
    result.push('other');
  }
  return result;
}

console.log(sumWithLabels([1, 2, 3, 1, 2]).join(','));
