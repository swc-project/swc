
            console.log(function() {
                return function() {
                    let def = function() {
                        return {
                            id: 'fakeId',
                            ui: 'something'
                        };
                    }();
                    return {
                        def,
                        ui: function(def) {
                            let uis = [];
                            uis.push(def.ui);
                            return uis;
                        }(def)
                    };
                }();
            }());
        