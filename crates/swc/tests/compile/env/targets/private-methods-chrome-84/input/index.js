export class WithPrivateMethod {
    a = this.#m();
    #b = this.#m();
    static s = WithPrivateMethod.#sm();

    #m() {
        return 1;
    }

    static #sm() {
        return 2;
    }

    get #g() {
        return this.#b;
    }

    set #g(v) {
        this.#b = v;
    }

    run() {
        this.#g = this.#g + 1;
        return this.#g;
    }
}
