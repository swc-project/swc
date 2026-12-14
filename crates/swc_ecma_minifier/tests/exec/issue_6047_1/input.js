
        let foo = () => 1;

        const obj = {
            get 0() {
                foo = () => 2;
                return 40;
            },
        };
        console.log(obj)

        var c = obj[0];

        console.log(foo(c));
        