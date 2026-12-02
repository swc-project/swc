//// [optionalChainingInParameterBindingPattern.2.ts]
// https://github.com/microsoft/TypeScript/issues/36295
var a = function a() {
    return undefined;
};
(function(param) {
    var tmp = param[function() {
        var _a;
        return (_a = a()) === null || _a === void 0 ? void 0 : _a.d;
    }()], c = tmp === void 0 ? "" : tmp;
    var a1;
})();
var x = "";
(function(param) {
    var c = param[function() {
        var _a;
        return (_a = a()) === null || _a === void 0 ? void 0 : _a.d;
    }()], d = arguments.length > 1 && arguments[1] !== void 0 ? arguments[1] : x;
    var x1;
})();
