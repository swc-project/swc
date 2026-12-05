// The superclass expression is evaluated before computed keys of class
// elements.
const order = [];

class Base {}

function base() {
    order.push("extends");
    return Base;
}

function key(name) {
    order.push(name);
    return name;
}

class C extends base() {
    [key("field")] = 42;
    static [key("static")] = 1;
}

console.log(order.join(","));
expect(order).toEqual(["extends", "field", "static"]);
expect(new C().field).toBe(42);
expect(C.static).toBe(1);

order.length = 0;
const D = class extends base() {
    [key("expr")] = 1;
};
expect(order).toEqual(["extends", "expr"]);
expect(new D().expr).toBe(1);

// Computed method keys and static fields that use `super` keep the order.
order.length = 0;
class Base2 {
    static greet() {
        return "hi";
    }
}
function base2() {
    order.push("extends");
    return Base2;
}
class E extends base2() {
    [key("method")]() {
        return 1;
    }
    [key("field")] = 2;
    static greeting = super.greet();
}
expect(order).toEqual(["extends", "method", "field"]);
expect(new E().method()).toBe(1);
expect(new E().field).toBe(2);
expect(E.greeting).toBe("hi");
