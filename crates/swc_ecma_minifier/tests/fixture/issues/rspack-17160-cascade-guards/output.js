(()=>{
    "use strict";
    let lazy = (fn)=>()=>fn, make = (name)=>Object.assign({}, {
            name
        });
    console.log(make("alias").name), console.log("effect"), make("effect"), lazy(()=>console.log("kept"))()();
    // A chain of lazy initializers whose only reads are in dropped
    // initializers.
    lazy(()=>console.log("reassigned"));
    lazy(()=>console.log("reassigned 2"))()(), console.log("done");
})();
