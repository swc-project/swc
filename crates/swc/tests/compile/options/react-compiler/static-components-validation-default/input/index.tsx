// Creates a component during render that captures a prop. Only the
// `validateStaticComponents` validation reports it.
export function Item({ label }: { label: string }) {
  function Row() {
    return <li>{label}</li>;
  }
  return <Row />;
}
