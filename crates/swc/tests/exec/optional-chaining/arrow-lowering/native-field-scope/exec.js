const order = [];

class Base {
    get() { return { name: this.name }; }
}

function base() {
    order.push("extends");
    return Base;
}

function key() {
    order.push("key");
    return "key";
}

class Selection extends base() {
    [key()] = 42;
    name = "ok";
    value = super.get()?.name;
}

expect(order).toEqual(["extends", "key"]);
const selection = new Selection();
expect(selection.key).toBe(42);
expect(selection.value).toBe("ok");
