
        console.log(doSomething())

        function doSomething() {
            return fabricateEvent()
        }

        function fabricateEvent() {
            let def = createEventDef()

            return {
                def,
                ui: compileEventUi(def),
            }
        }

        function compileEventUi(def) {
            let uis = []
            uis.push(def.ui)
            return uis
        }

        function createEventDef() {
            return {
                id: 'fakeId',
                ui: 'something'
            }
        }
        