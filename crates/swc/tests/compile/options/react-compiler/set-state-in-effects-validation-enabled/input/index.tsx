import { useEffect, useState } from 'react';

// Calls `setState` synchronously in an effect. Only the
// `validateNoSetStateInEffects` validation reports it.
export function Mirror({ value }: { value: string }) {
  const [copy, setCopy] = useState(value);
  useEffect(() => {
    setCopy(value);
  }, [value]);
  return <span>{copy}</span>;
}
