const React = {
    createElement(type) { return type; },
    Fragment(strings) { return strings[0]; },
};

const Item = {};
const Increment = (n) => n + 1;
let key = "slot";
const value = ["next"];

const assigned = <Item />
[key] = value;
expect(assigned).toBe(value);
expect(Item.slot).toBe(value);
expect(key).toBe("slot");

let html = "body", rest = "rest", toggle;
toggle = <Item>more</Item>
[html, rest] = value;
expect(toggle).toBe(value);
expect(Item.rest).toBe(value);
expect([html, rest]).toEqual(["body", "rest"]);

const called = <Increment></Increment>
(41);
expect(called).toBe(42);

const tagged = <></>
`hello`;
expect(tagged).toBe("hello");

expect(<Item />[key]).toBe(value);
expect(<Increment />(41)).toBe(42);
expect(<></>`hello`).toBe("hello");

<Item />;
[key] = value;
expect(key).toBe("next");
