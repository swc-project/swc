
        function foo(bit) {
            a = !(bit & 1)
            b = !(bit & 2)
            return a + b
        };
        
        console.log(foo(1));
        