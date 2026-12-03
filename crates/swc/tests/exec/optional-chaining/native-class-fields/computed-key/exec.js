function* createSelection(make) {
    class Selection {
        [make()?.key(yield "key")] = 42;
    }
    return new Selection();
}

const iterator = createSelection(() => ({
    key(name) {
        return name;
    },
}));

expect(iterator.next()).toEqual({ value: "key", done: false });
const result = iterator.next("chosen");
expect(result.done).toBe(true);
expect(result.value.chosen).toBe(42);
