let _key;
// The superclass expression refers to the name of the class expression, so
// it is not moved out of the class with the computed key.
const K = (_key = key(), class Inner1 extends base(()=>Inner) {
    constructor(...args){
        super(...args), _define_property(this, _key, 1);
    }
});
