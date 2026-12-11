(()=>{
    "use strict";
    let make = (name)=>Object.assign({}, {
            name
        });
    console.log(make("a").name), console.log(make("b").name), console.log(make("c").name), make("d"), make("e"), console.log("done");
})();
