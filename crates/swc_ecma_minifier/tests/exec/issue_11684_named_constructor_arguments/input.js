
        const effects = [];
        const effect = value => {
            effects.push(value);
            return value;
        };

        function FunctionCtor(value) {
            this.value = value;
        }

        class ClassCtor {
            constructor(value) {
                this.value = value;
            }
        }

        function ArgumentsCtor() {
            this.values = Array.from(arguments);
        }

        class RestCtor {
            constructor(...values) {
                this.values = values;
            }
        }

        const functionValue = new FunctionCtor(
            effect("function-used"),
            0,
            effect("function-extra-a"),
            1,
            effect("function-extra-b")
        );
        const classValue = new ClassCtor(
            effect("class-used"),
            0,
            effect("class-extra-a"),
            1,
            effect("class-extra-b")
        );
        const argumentsValue = new ArgumentsCtor(1, 2, 3);
        const restValue = new RestCtor(1, 2, 3);

        console.log(JSON.stringify({
            effects,
            functionValue: functionValue.value,
            classValue: classValue.value,
            argumentsValue: argumentsValue.values,
            restValue: restValue.values,
        }));
        