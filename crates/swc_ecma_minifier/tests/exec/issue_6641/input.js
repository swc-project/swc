
        const iota = (i => () => 1 << ++i)(-1);

        const a = iota(), b = iota();
            
        console.log(a, b);
        