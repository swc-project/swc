
        function test(a, b) {
            let wrapper = (e) => e
            wrapper = (e) => (["not", e])
            if (a) {
                return wrapper(b)
            }
            return wrapper(1)
        }
        console.log(test(true, "bad"))
        