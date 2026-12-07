import type {
    EsParserConfig,
    ReactCompilerEnvironmentConfig,
    TsParserConfig,
} from "@swc/types";

import * as binding from "./binding";

export type {
    Diagnostic,
    DiagnosticDetail,
    DiagnosticLocation,
    DiagnosticPosition,
} from "./binding";

/**
 * The `syntax` shapes `lint`/`lintSync` accept. Deliberately narrower than
 * `@swc/types`'s `ParserConfig` (which also includes `FlowParserConfig`):
 * this crate only enables `swc_ecma_parser`'s `typescript` feature, not
 * `flow`, so the compiled `Syntax` enum has no `Flow` variant — passing a
 * Flow config would type-check against the wider `ParserConfig` but fail
 * at runtime with a confusing `unknown variant 'flow'` error. Excluding it
 * here turns that into a compile-time error instead.
 */
export type LintSyntax = TsParserConfig | EsParserConfig;

/**
 * Compiler options that `lint`/`lintSync` accept. The names match
 * `jsc.transform.reactCompiler` in `.swcrc`. An unset option keeps the
 * compiler default.
 *
 * To report the same rules as `eslint-plugin-react-hooks` 7.1.1, use:
 *
 * ```ts
 * {
 *     flowSuppressions: false,
 *     environment: {
 *         validateNoSetStateInEffects: true,
 *         validateStaticComponents: true,
 *         validateNoImpureFunctionsInRender: true,
 *         validateNoJSXInTryStatements: true,
 *         validateNoFreezingKnownMutableFunctions: true,
 *         validateNoDerivedComputationsInEffects: true,
 *         validateNoCapitalizedCalls: [],
 *     },
 * }
 * ```
 */
export interface LintOptions {
    /**
     * Let Flow suppression comments opt a function out of compilation.
     *
     * Defaults to `true`.
     */
    flowSuppressions?: boolean;

    /**
     * Overrides for the compiler's `environment` options.
     */
    environment?: ReactCompilerEnvironmentConfig;
}

/**
 * TODO
 */
export async function isReactCompilerRequired(code: Buffer) {
    return await binding.isReactCompilerRequired(code);
}

/**
 * TODO
 */
export function isReactCompilerRequiredSync(code: Buffer): boolean {
    return binding.isReactCompilerRequiredSync(code);
}

function encodeJson(value?: LintSyntax | LintOptions): Buffer | undefined {
    return value === undefined ? undefined : Buffer.from(JSON.stringify(value));
}

/**
 * Lints `code` for React Compiler rule violations without compiling it.
 *
 * `syntax` defaults to plain ECMAScript (no JSX/TSX/decorators) when
 * omitted, matching `@swc/core`'s own default — pass an explicit `syntax`
 * for TypeScript, JSX, or decorator syntax.
 *
 * `options` turns compiler validations on or off. Without it, the compiler
 * defaults apply. See {@link LintOptions}.
 */
export async function lint(
    code: string,
    syntax?: LintSyntax,
    options?: LintOptions,
): Promise<binding.Diagnostic[]> {
    return await binding.lint(code, encodeJson(syntax), encodeJson(options));
}

/**
 * Synchronous variant of {@link lint}.
 */
export function lintSync(
    code: string,
    syntax?: LintSyntax,
    options?: LintOptions,
): binding.Diagnostic[] {
    return binding.lintSync(code, encodeJson(syntax), encodeJson(options));
}
