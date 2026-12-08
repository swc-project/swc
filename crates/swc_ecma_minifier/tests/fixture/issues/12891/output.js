let getDefaults = ()=>JSON.parse("{\"theme\":\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"}");
export const resolve = (input)=>void 0 === input ? {
        config: getDefaults()
    } : "function" == typeof input ? {
        config: input(getDefaults())
    } : {
        config: Object.assign(getDefaults(), input)
    };
console.log(JSON.stringify(resolve())), console.log(JSON.stringify(resolve((c)=>({
        ...c,
        wrapped: !0
    })))), console.log(JSON.stringify(resolve({
    extra: 1
})));
let getInlineDefaults = ()=>JSON.parse("{\"theme\":\"yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\"}");
export const resolveInline = (input)=>void 0 === input ? {
        config: getInlineDefaults()
    } : "function" == typeof input ? {
        config: input(getInlineDefaults())
    } : {
        config: Object.assign(getInlineDefaults(), input)
    };
console.log(JSON.stringify(resolveInline())), console.log(JSON.stringify(resolveInline((c)=>({
        ...c,
        wrapped: !0
    })))), console.log(JSON.stringify(resolveInline({
    extra: 1
})));
