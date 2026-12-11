(()=>{
    "use strict";
    let log = (name)=>()=>console.log(name);
    // A call above the initializer of `var` throws, so it must stay.
    try {
        early();
    } catch (e) {
        console.log("early", e instanceof TypeError);
    }
    var early = (fn)=>function() {
            return fn;
        };
    ((fn = log("default")())=>()=>fn)();
    try {
        (({ fn })=>()=>fn)();
    } catch (e) {
        console.log("destructure", e instanceof TypeError);
    }
    ((fn)=>(fn(), ()=>fn))(log("reassigned")), log("side effect")(), log("argument")(), console.log("used");
})();
