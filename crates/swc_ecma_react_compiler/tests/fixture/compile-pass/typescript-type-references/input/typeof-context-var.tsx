export function Component(props: { a: any; b: any; cond: boolean }) {
  let value = props.a;
  if (props.cond) {
    value = props.b;
  }
  const parse = (raw: any) => {
    return raw as typeof value;
  };
  return <Child onParse={parse} value={value} />;
}
