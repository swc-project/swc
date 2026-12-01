class Selection {
    #value = 42;

    static read(make, value = make()?.#value) {
        return value;
    }
}

expect(Selection.read(() => new Selection())).toBe(42);
expect(Selection.read(() => null)).toBeUndefined();
