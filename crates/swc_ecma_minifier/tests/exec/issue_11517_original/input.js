
const buildErrorLog = ({
  errorType,
  mode,
}) => {
  const isModeA = mode === 'modeA';
  const isModeB = mode === 'modeB';

  if (errorType === 'A_ERROR') {
    const message = 'A error occurred';
    return { fieldX: true, fieldY: true, message };
  }
  if (errorType === 'B_ERROR') {
    const message = 'B error occurred';
    return { fieldX: true, fieldY: true, message };
  }
  return { fieldX: true, fieldY: true, message: 'Invalid configuration' };
};

console.log(buildErrorLog({ errorType: 'A_ERROR', mode: 'modeA' }).message);
console.log(buildErrorLog({ errorType: 'B_ERROR', mode: 'modeB' }).message);
console.log(buildErrorLog({ errorType: 'C_ERROR', mode: 'modeA' }).message);
