
    function f() {
        console.log(a)
        a--;
        console.log(a)
        try {
            console.log(a)
            a++;
            console.log(a)
            x();
        } catch (a) {
            if (a) var a;
            var a = 10;
        }
        console.log(a)
    }
    f();
    