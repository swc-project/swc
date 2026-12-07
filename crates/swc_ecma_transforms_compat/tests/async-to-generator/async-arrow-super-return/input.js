class A {
    async h() {
        return 1;
    }
}
class B extends A {
    async h() {
        return t(async () => super.h());
    }
    m() {
        return t(async () => {
            await 0;
            return super.h();
        });
    }
}
