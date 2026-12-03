//// [optionalChainingInParameterBindingPattern.2.ts]
// https://github.com/microsoft/TypeScript/issues/36295
const a = ()=>undefined;
(({ [(()=>{
    var _a;
    return (_a = a()) === null || _a === void 0 ? void 0 : _a.d;
})()]: c = "" })=>{
    var a1;
})();
const x = "";
(({ [(()=>{
    var _a;
    return (_a = a()) === null || _a === void 0 ? void 0 : _a.d;
})()]: c }, d = x)=>{
    var x1;
})();
