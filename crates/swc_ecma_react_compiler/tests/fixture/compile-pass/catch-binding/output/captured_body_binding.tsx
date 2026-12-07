import { c as _c } from "react/compiler-runtime";
import { useState } from "react";
export function Form(t0) {
    const $ = _c(8);
    const { submit } = t0;
    let t1;
    if ($[0] === Symbol.for("react.memo_cache_sentinel")) {
        t1 = {};
        $[0] = t1;
    } else {
        t1 = $[0];
    }
    const [errors, setErrors] = useState(t1);
    let t2;
    if ($[1] !== submit) {
        t2 = async ()=>{
            ;
            try {
                await submit();
            } catch (t3) {
                const e = t3;
                const fieldErrors = e.fieldErrors;
                setErrors((prev)=>{
                        ...prev,
                        ...fieldErrors
                    });
            }
        };
        $[1] = submit;
        $[2] = t2;
    } else {
        t2 = $[2];
    }
    const onClick = t2;
    let t3;
    if ($[3] !== errors) {
        t3 = Object.keys(errors);
        $[3] = errors;
        $[4] = t3;
    } else {
        t3 = $[4];
    }
    let t4;
    if ($[5] !== onClick || $[6] !== t3.length) {
        t4 = <button onClick={onClick}>{t3.length}</button>;
        $[5] = onClick;
        $[6] = t3.length;
        $[7] = t4;
    } else {
        t4 = $[7];
    }
    return t4;
}
