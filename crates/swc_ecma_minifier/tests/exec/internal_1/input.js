
    function H (x) {
        return function (y, z) {
            return x._ + y + z
        }
    }
    
    function P () {
        var a = 0
        a = {
            _: 1
        }
        a.calc = H(a)
        return a
    }
    
    console.log(P().calc(1, 1))
    