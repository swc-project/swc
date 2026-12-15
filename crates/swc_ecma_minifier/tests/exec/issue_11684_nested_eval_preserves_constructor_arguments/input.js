
        class ReplacementClass {
            constructor(value) {
                this.value = value;
            }
        }

        function ReplacementFunction(value) {
            this.value = value;
        }

        class OuterClass {}

        function constructOuterClassAfterEval() {
            // Direct eval in a child scope can replace an outer constructor binding.
            eval("OuterClass = ReplacementClass");
            return new OuterClass("class-eval", "extra");
        }

        function OuterFunction() {}

        function constructOuterFunctionAfterEval() {
            eval("OuterFunction = ReplacementFunction");
            return new OuterFunction("function-eval", "extra");
        }

        const classValue = constructOuterClassAfterEval();
        const functionValue = constructOuterFunctionAfterEval();

        console.log(JSON.stringify({
            classValue: classValue.value,
            functionValue: functionValue.value,
        }));
        