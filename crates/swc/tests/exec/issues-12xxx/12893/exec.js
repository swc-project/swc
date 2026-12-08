async function awaitCallTag(g) {
    return (await g())`x`;
}

async function awaitTag(g) {
    return (await g)`y`;
}

function* yieldTag() {
    return (yield 1)`z`;
}

const tag = (s) => "tagged:" + s[0];

const it = yieldTag();
it.next();
console.log(it.next(tag).value);

awaitCallTag(async () => tag)
    .then((v) => {
        console.log(v);
        return awaitTag(Promise.resolve(tag));
    })
    .then(console.log, console.error);
