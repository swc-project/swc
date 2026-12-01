class Base {
    get() { return { name: this.name }; }
}

class Selection extends Base {
    name = "ok";

    *read({ value = super.get()?.name } = {}) {
        yield value;
    }
}

function* define({ Type = get()?.make(class extends this.Base {
    [this.key]() { return "ok"; }
}) }) {
    yield Type;
}

function get() {
    return { make(Type) { return Type; } };
}

expect(new Selection().read().next().value).toBe("ok");
expect(Selection.prototype.read.toString()).not.toContain("=>");
const Type = define.call({ Base, key: "value" }, {}).next().value;
const instance = new Type();
expect(instance instanceof Base).toBe(true);
expect(instance.value()).toBe("ok");
