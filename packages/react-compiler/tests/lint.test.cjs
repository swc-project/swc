const test = require("node:test");
const assert = require("node:assert/strict");

const reactCompiler = require("../index.js");

const REF_ACCESS_SOURCE = `
import { useRef } from 'react';

function App() {
    const ref = useRef(1);
    return ref.current;
}
`;

test("lintSync reports a rule violation with rule metadata", () => {
    const diagnostics = reactCompiler.lintSync(REF_ACCESS_SOURCE);

    assert.equal(diagnostics.length, 1);
    assert.equal(diagnostics[0].severity, "error");
    assert.equal(diagnostics[0].ruleId, "refs");
    assert.equal(diagnostics[0].category, "Refs");
});

test("lintSync returns no diagnostics for non-React code", () => {
    const diagnostics = reactCompiler.lintSync("const x = 1;");

    assert.deepEqual(diagnostics, []);
});

test("lint (async) matches lintSync", async () => {
    const syncResult = reactCompiler.lintSync(REF_ACCESS_SOURCE);
    const asyncResult = await reactCompiler.lint(REF_ACCESS_SOURCE);

    assert.deepEqual(asyncResult, syncResult);
});

test("lintSync accepts an explicit ecmascript syntax", () => {
    const diagnostics = reactCompiler.lintSync(REF_ACCESS_SOURCE, {
        syntax: "ecmascript",
        jsx: true,
    });

    assert.equal(diagnostics.length, 1);
    assert.equal(diagnostics[0].ruleId, "refs");
});

const SET_STATE_IN_EFFECT_SOURCE = `
import { useEffect, useState } from 'react';

export function Mirror({ value }) {
    const [copy, setCopy] = useState(value);
    useEffect(() => {
        setCopy(value);
    }, [value]);
    return <span>{copy}</span>;
}
`;

const JSX_SYNTAX = { syntax: "ecmascript", jsx: true };

test("lintSync reports opt-in validations only when options enable them", () => {
    assert.deepEqual(
        reactCompiler.lintSync(SET_STATE_IN_EFFECT_SOURCE, JSX_SYNTAX),
        [],
    );

    const diagnostics = reactCompiler.lintSync(SET_STATE_IN_EFFECT_SOURCE, JSX_SYNTAX, {
        environment: { validateNoSetStateInEffects: true },
    });

    assert.equal(diagnostics.length, 1);
    assert.equal(diagnostics[0].ruleId, "set-state-in-effect");
});

test("lint (async) accepts options", async () => {
    const options = { environment: { validateNoSetStateInEffects: true } };
    const syncResult = reactCompiler.lintSync(SET_STATE_IN_EFFECT_SOURCE, JSX_SYNTAX, options);
    const asyncResult = await reactCompiler.lint(SET_STATE_IN_EFFECT_SOURCE, JSX_SYNTAX, options);

    assert.deepEqual(asyncResult, syncResult);
});

test("lintSync rejects unknown options", () => {
    assert.throws(
        () => reactCompiler.lintSync("const x = 1;", undefined, { environment: { unknown: true } }),
        /invalid `options`/,
    );
});
