
        let foo = () => 1;

        const obj = new Proxy({}, {
            get () {
                foo = () => 2;
                return 40;
            },
        });
        console.log(obj)

        var c = obj[0];

        console.log(foo(c));
        