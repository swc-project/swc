
        const props = {'a': 1, 'b': 2};
        const isBox = 'a' in props || 'b' in props;
        for (const p in props) {
            delete props[p];
        }
        console.log(isBox);
        