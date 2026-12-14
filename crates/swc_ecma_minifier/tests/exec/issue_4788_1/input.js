
    let id = 0;

    const obj = {
        get foo() {
            console.log("foo", id++);
        },
    };

    obj.foo;

    const obj2 = {
        ...obj,
    };

    obj2.foo;

    const obj3 = {
        ...obj,
        foo: 1,
    };

    obj3.foo;
    