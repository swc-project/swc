const log = [];
function resource(name) {
    return {
        [Symbol.dispose] () {
            log.push("dispose " + name);
        }
    };
}
for(using a = resource("a"); 0;)log.push("unreachable");
log.push("after a");
for(using b = resource("b");;)break;
log.push("after b"), console.log(log.join(","));
