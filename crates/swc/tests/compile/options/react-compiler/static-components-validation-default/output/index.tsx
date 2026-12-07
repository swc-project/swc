// Creates a component during render that captures a prop. Only the
// `validateStaticComponents` validation reports it.
export function Item(param) {
    var label = param.label;
    function Row() {
        return /*#__PURE__*/ React.createElement("li", null, label);
    }
    return /*#__PURE__*/ React.createElement(Row, null);
}
