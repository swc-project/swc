class Selection {
    #name = "ok";

    name = this.get().#name;
    selected = make().#method?.();

    get() {
        return this;
    }

    get #method() {
        return function () {
            return this.#name;
        };
    }
}
