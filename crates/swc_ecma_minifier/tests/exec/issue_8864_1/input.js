
        class Renderer {
            renderStaticFrame(string1, string2) {
            const line1Text = `${string1} and ${string2}`.toUpperCase();
            const line2Text = 'line 2 text'.toUpperCase();
        
            const text = `${line1Text}
${line2Text}`;
            return text;
            }
        }
      
        console.log(new Renderer().renderStaticFrame('a', 'b'));
      