
        var foo = function foo() {
            var walker = 0;
            var arr = [];
            function bar(defaultValue) {
                var myIndex = walker;
                walker += 1;
                console.log({
                    arr: arr
                });
                if (arr.length < myIndex + 1) {
                    arr[myIndex] = defaultValue;
                }
            }
            return bar;
        };
        var bar = foo();
        bar(null);
        bar(null);
        bar(null);
        bar(null);
        bar(null);
    