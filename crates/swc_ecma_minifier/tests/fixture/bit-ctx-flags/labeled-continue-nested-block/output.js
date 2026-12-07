// A `continue` to an outer label must keep its target when statements are
// prepended inside a nested block of the labeled loop.
var log = [];
console.log(function() {
    outer: for(var i = 0; i < 3; i++){
        i1 = i, log.push("se" + i1);
        var i1, keep = 2 * i;
        log.push(keep);
        for(var j = 0; j < 3; j++){
            if (1 == j) continue outer;
            log.push("j" + j);
        }
    }
    return log.join();
}());
