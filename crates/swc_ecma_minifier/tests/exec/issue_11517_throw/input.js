
function validate(type) {
  try {
    if (type === 'invalid1') {
      const err = 'Error type 1';
      throw new Error(err);
    }
    if (type === 'invalid2') {
      const err = 'Error type 2';
      throw new Error(err);
    }
    return 'valid';
  } catch (e) {
    return e.message;
  }
}

console.log(validate('invalid1'));
console.log(validate('invalid2'));
console.log(validate('valid'));
