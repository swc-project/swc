
        if (
            // incorrect:
            "😋📋👌".length === 3
    
            // correct:
            // "😋📋👌".length === 6
        ) {
            // side effect
            new Response(123);
        }
        console.log('PASS');
        