class A {
    h() {
        return _async_to_generator(function*() {
            return 1;
        })();
    }
}
class B extends A {
    h() {
        var _superprop_get_h = ()=>super.h;
        return _async_to_generator(function*() {
            return t(()=>{
                var _this = this, _superprop_get_h1 = ()=>_superprop_get_h();
                return _async_to_generator(function*() {
                    return _superprop_get_h1().call(_this);
                })();
            });
        })();
    }
    m() {
        return t(()=>{
            var _this = this, _superprop_get_h = ()=>super.h;
            return _async_to_generator(function*() {
                yield 0;
                return _superprop_get_h().call(_this);
            })();
        });
    }
}
