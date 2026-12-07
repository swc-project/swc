// A `continue` to an outer label must keep its target when statements are
// prepended inside a nested block of the labeled loop.
var log = [];
function sideEffect(i) {
    log.push("se" + i);
    return i;
}
function run() {
    outer: for (var i = 0; i < 3; i++) {
        var u1 = sideEffect(i), keep = i * 2;
        log.push(keep);
        for (var j = 0; j < 3; j++) {
            if (j == 1) continue outer;
            log.push("j" + j);
        }
    }
    return log.join();
}
console.log(run());
