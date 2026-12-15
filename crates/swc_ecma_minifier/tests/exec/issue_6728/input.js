
        async function foo() {
            if (undefined_var_1) {
              let replace;
            
              if (undefined_var_2) {
                replace = 1;
              } else {
                replace = 2;
              }
            
              await a({ replace })
            }
        }
        console.log('PASS')
        