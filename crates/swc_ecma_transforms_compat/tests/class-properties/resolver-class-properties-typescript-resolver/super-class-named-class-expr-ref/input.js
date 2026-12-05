// The superclass expression refers to the name of the class expression, so
// it is not moved out of the class with the computed key.
const K = class Inner extends base(() => Inner) {
    [key()] = 1;
};
