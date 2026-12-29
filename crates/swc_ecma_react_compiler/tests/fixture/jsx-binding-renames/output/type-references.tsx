import { c as _c } from "react/compiler-runtime";
import { useReactTable } from "@tanstack/react-table";
import { useEffect } from "react";
function Toolbar(_props: {
    table: unknown;
}) {
    const $ = _c(1);
    let t0;
    if ($[0] === Symbol.for("react.memo_cache_sentinel")) {
        t0 = <button/>;
        $[0] = t0;
    } else {
        t0 = $[0];
    }
    return t0;
}
function copy<T>(x: T): T {
    return x;
}
export function Page() {
    useEffect(()=>{
        const table = "shadow";
        console.log(table);
    }, []);
    const table_0 = useReactTable({});
    const copied = copy<typeof table_0>(table_0);
    const cast = copied as typeof table_0;
    return <Toolbar table={cast}/>;
}
