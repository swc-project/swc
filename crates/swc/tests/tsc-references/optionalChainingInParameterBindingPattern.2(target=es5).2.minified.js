//// [optionalChainingInParameterBindingPattern.2.ts]
var _a, a = function() {};
(void 0)[null == (_a = a()) ? void 0 : _a.d], function(param) {
    var _a;
    param[null == (_a = a()) ? void 0 : _a.d], arguments.length > 1 && void 0 !== arguments[1] && arguments[1];
}();
