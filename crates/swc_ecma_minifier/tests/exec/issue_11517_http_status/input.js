
function getStatusMessage(status) {
  if (status === 200) {
    const message = 'OK';
    return { status, message, success: true };
  }
  if (status === 201) {
    const message = 'Created';
    return { status, message, success: true };
  }
  if (status === 400) {
    const message = 'Bad Request';
    return { status, message, success: true };
  }
  if (status === 404) {
    const message = 'Not Found';
    return { status, message, success: true };
  }
  if (status === 500) {
    const message = 'Internal Server Error';
    return { status, message, success: true };
  }
  return { status, message: 'Unknown', success: false };
}

console.log(getStatusMessage(200).message);
console.log(getStatusMessage(201).message);
console.log(getStatusMessage(400).message);
console.log(getStatusMessage(404).message);
console.log(getStatusMessage(500).message);
console.log(getStatusMessage(999).message);
