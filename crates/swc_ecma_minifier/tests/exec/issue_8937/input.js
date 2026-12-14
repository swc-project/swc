
        class Container {
            constructor(v) {
                this.a= v;
            }
            add(x) {
                this.a += x;
            }
            toString() {
                return this.a.toString();
            }
        };
        let x = Math.random();
        let a = new Container(x);
        let b = new Container(x+1);
        let comp = a < b;
        while (a < b) {
            a.add(1);
        }
        console.log(comp ? 'smaller' : 'not smaller');
        