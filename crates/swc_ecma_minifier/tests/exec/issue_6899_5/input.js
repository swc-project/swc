
        console.log("The result should be 0. And it is:", function(n, e) {
            var r = Math.abs(n - e);
        
            function t(e) {
                return e < n
            }
        
            function u(n) {
                return n > e
            }
        
            function c(n) {
                return t(n) || u(n)
            }
            return {
                constrain: function(r) {
                    return c(r) ? (t(r) ? n : e) : r
                },
                
            }
        }(0, 3).constrain(-1));
        