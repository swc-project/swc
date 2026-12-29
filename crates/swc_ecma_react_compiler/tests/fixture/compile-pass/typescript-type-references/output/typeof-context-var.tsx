import { c as _c } from "react/compiler-runtime";
export function Component(props: {
    a: any;
    b: any;
    cond: boolean;
}) {
    const $ = _c(6);
    let value;
    if ($[0] !== props.a || $[1] !== props.b || $[2] !== props.cond) {
        value = props.a;
        if (props.cond) {
            value = props.b;
        }
        $[0] = props.a;
        $[1] = props.b;
        $[2] = props.cond;
        $[3] = value;
    } else {
        value = $[3];
    }
    const parse = _temp;
    let t0;
    if ($[4] !== value) {
        t0 = <Child onParse={parse} value={value}/>;
        $[4] = value;
        $[5] = t0;
    } else {
        t0 = $[5];
    }
    return t0;
}
function _temp(raw) {
    return raw as typeof value;
}
