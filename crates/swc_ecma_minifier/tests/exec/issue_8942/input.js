
        'use strict';
        const k = (() => {
            let x = 1;
            x **= undefined / x;
            return x;
        })();
        console.log(k);
        