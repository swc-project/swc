
    const obj = {
        1: function () {
            const foo = 1;
            return {
                test: function (s) {
                    return eval(s)
                }
            }
        },
        2: function foo(mod1) {
            console.log(mod1.test('foo'))
        }
    };
    
    
    obj[2](obj[1]());
    