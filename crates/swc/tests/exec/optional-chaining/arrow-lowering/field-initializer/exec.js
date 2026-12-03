class Base {
    getValue() {
        return { name: this.name };
    }
}

function* createDerived(make) {
    class Derived extends Base {
        [make()?.key(yield "key")] = 42;
        name = "ok";
        fromThis = this.getValue()?.name;
        fromSuper = super.getValue()?.name;
    }
    return new Derived();
}

const iterator = createDerived(() => ({
    key(name) {
        return name;
    },
}));

expect(iterator.next()).toEqual({ value: "key", done: false });
const result = iterator.next("computed");
expect(result.done).toBe(true);
expect(result.value.computed).toBe(42);
expect(result.value.fromThis).toBe("ok");
expect(result.value.fromSuper).toBe("ok");
