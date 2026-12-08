import { _ as _sliced_to_array } from "@swc/helpers/_/_sliced_to_array";
import { useEffect, useState } from 'react';
// Calls `setState` synchronously in an effect. Only the
// `validateNoSetStateInEffects` validation reports it.
export function Mirror(param) {
    var value = param.value;
    var _useState = _sliced_to_array(useState(value), 2), copy = _useState[0], setCopy = _useState[1];
    useEffect(function() {
        setCopy(value);
    }, [
        value
    ]);
    return /*#__PURE__*/ React.createElement("span", null, copy);
}
