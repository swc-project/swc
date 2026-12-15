
    function module() {
        function a() {
            if (a.isInit) return;
            a.isInit = true;

            console.log('run')
        }

        function b() {
            a();

            console.log('after');
        }

        b();
        b();
    }

    module();
    