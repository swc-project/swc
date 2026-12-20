# Changelog
## [swc_core@v88.0.0] - 2026-12-20

### Bug Fixes



- **(es/minifier)** Replace hoisted props accessed with template literal keys ([#12927](https://github.com/swc-project/swc/issues/12927)) ([025ca5c](https://github.com/swc-project/swc/commit/025ca5cfff900c157194a31006b6de4877f4e84c))


- **(es/typescript)** Elide unused pragma imports with the automatic JSX runtime ([#12925](https://github.com/swc-project/swc/issues/12925)) ([18842b7](https://github.com/swc-project/swc/commit/18842b7807c7718afecc19d15edebc8152120a22))
  - **BREAKING**: Elide unused pragma imports with the automatic JSX runtime ([#12925](https://github.com/swc-project/swc/issues/12925))


- **(malloc)** Use mimalloc v2 to avoid crashes in Node.js addons ([#12928](https://github.com/swc-project/swc/issues/12928)) ([5358067](https://github.com/swc-project/swc/commit/53580677d19f5288fad9ceb2e4120d7e9969f19c))

## [swc_core@v87.0.2] - 2026-12-19

### Features



- **(es/codegen)** Expose the source map scopes encoder ([#12918](https://github.com/swc-project/swc/issues/12918)) ([de00d7c](https://github.com/swc-project/swc/commit/de00d7cbbe9d37f0363e0837cd4e228f4d57bd1a))

## [swc_core@v87.0.1] - 2026-12-15

### Testing



- **(es/minifier)** Move execution tests to fixture files ([#12913](https://github.com/swc-project/swc/issues/12913)) ([1f647c0](https://github.com/swc-project/swc/commit/1f647c05a39976bf3d5938dea60e7879a86b4a70))

## [swc_core@v87.0.0] - 2026-12-14

### Bug Fixes



- **(es/fixer)** Keep parentheses around `await` and `yield` template tags ([#12894](https://github.com/swc-project/swc/issues/12894)) ([228dbe3](https://github.com/swc-project/swc/commit/228dbe3023a32dc5a8dc0f903b512ef2310bd029))


- **(es/react-compiler)** Put catch body declarations in the catch clause scope ([#12888](https://github.com/swc-project/swc/issues/12888)) ([56a8215](https://github.com/swc-project/swc/commit/56a821501eeeae17c153d60b30aa1fe19d49210a))


- **(html/codegen)** Escape `<` and `&` after a possible character reference ([#12897](https://github.com/swc-project/swc/issues/12897)) ([55b4656](https://github.com/swc-project/swc/commit/55b46566fe4e2c6dff7894b8eee7b808723e5d4c))


- **(node)** Skip the namespace mode check with the native cache opt-out ([#12906](https://github.com/swc-project/swc/issues/12906)) ([153c0e2](https://github.com/swc-project/swc/commit/153c0e292e780b06660c28286bb0881730272296))


- **(node)** Skip the cache file mode check with the native cache opt-out ([#12912](https://github.com/swc-project/swc/issues/12912)) ([2927e69](https://github.com/swc-project/swc/commit/2927e695774f28eb335a9a9686db837f158acb31))

### Features



- **(es/react-compiler)** Expose the validation options of `eslint-plugin-react-hooks` ([#12889](https://github.com/swc-project/swc/issues/12889)) ([7cd3832](https://github.com/swc-project/swc/commit/7cd38329f1044696e281f77fb16c482ffa34a799))
  - **BREAKING**: Expose the validation options of `eslint-plugin-react-hooks` ([#12889](https://github.com/swc-project/swc/issues/12889))

### Miscellaneous Tasks



- **(deps)** Update npm ([#12910](https://github.com/swc-project/swc/issues/12910)) ([37551b8](https://github.com/swc-project/swc/commit/37551b8b92076e93cee09f8916f04fcd3a7cef3e))


- **(deps)** Update dependency dprint to v0.66.3 ([#12909](https://github.com/swc-project/swc/issues/12909)) ([e10e02d](https://github.com/swc-project/swc/commit/e10e02d1906f53c01857931d08e6cf4414b982e8))

## [swc_core@v86.0.2] - 2026-12-08

### Bug Fixes



- **(ci)** Adapt ecosystem CI to the `@antfu/ni` 0.23 API ([#12877](https://github.com/swc-project/swc/issues/12877)) ([cd644d8](https://github.com/swc-project/swc/commit/cd644d8f50825afde9bb78b248b3d62cd85f8e65))


- **(es/compat)** Fix private brand checks, superclass order, and private names in loops ([#12879](https://github.com/swc-project/swc/issues/12879)) ([6a42cff](https://github.com/swc-project/swc/commit/6a42cff43cb95fe2d2d614bae2896d57066537a5))


- **(es/minifier)** Count literal size when copying arrow functions ([#12892](https://github.com/swc-project/swc/issues/12892)) ([7bc228b](https://github.com/swc-project/swc/commit/7bc228b6306467d1d1011a9080a086a19c71dd1e))


- **(es/preset-env)** Enable `class_properties` pass when `Feature::PrivateMethods` is unsupported ([#12860](https://github.com/swc-project/swc/issues/12860)) ([d5fa069](https://github.com/swc-project/swc/commit/d5fa069919f016f5a082810833cdd91ac555feb8))

### Features



- **(es/minifier)** Inline uninitialized var  ([#12842](https://github.com/swc-project/swc/issues/12842)) ([8f0c44e](https://github.com/swc-project/swc/commit/8f0c44e8de0c322ce14c541d98cdfb99e53383fc))

### Miscellaneous Tasks



- **(deps)** Bump `par-core` to 2.1.0 and `par-iter` to 2.0.1 ([#12878](https://github.com/swc-project/swc/issues/12878)) ([d3f1923](https://github.com/swc-project/swc/commit/d3f19234546d5619a331553a737cad15650f831d))


- **(deps)** Update npm ([#12882](https://github.com/swc-project/swc/issues/12882)) ([4995754](https://github.com/swc-project/swc/commit/49957544a2049c4a57ff5ec7ff40387f0f3f7436))

### Refactor



- **(es/minifier)** Replace seven `BitCtx` flags with usage flags and arguments ([#12818](https://github.com/swc-project/swc/issues/12818)) ([85b8619](https://github.com/swc-project/swc/commit/85b86197a51f6822c00868bfec647467a7c6937d))

### Testing



- **(core)** Run the regexp modifiers test only where Node.js supports them ([#12876](https://github.com/swc-project/swc/issues/12876)) ([927dc9d](https://github.com/swc-project/swc/commit/927dc9d3c872f3fe7b8e521205607ad5d074b8bf))

### Ci



- Close untrusted PRs from a scheduled scan ([#12884](https://github.com/swc-project/swc/issues/12884)) ([de8958c](https://github.com/swc-project/swc/commit/de8958c3f4352723c6e31402b1c609d0e0572bba))


- Reset the milestone of merged PRs from push events ([#12886](https://github.com/swc-project/swc/issues/12886)) ([ca7275f](https://github.com/swc-project/swc/commit/ca7275ff06cee3fa7e93d55ec9bf0118befc8b5a))


- Lock merged PRs and their issues from push events ([#12885](https://github.com/swc-project/swc/issues/12885)) ([0d9e9a7](https://github.com/swc-project/swc/commit/0d9e9a7e25956a3a337f82ec32a8f1ad6860aa18))

## [swc_core@v86.0.1] - 2026-12-05

### Performance



- **(es/preset-env)** Compact core-js@2 and core-js@3 static data tables ([#12873](https://github.com/swc-project/swc/issues/12873)) ([1f1ca51](https://github.com/swc-project/swc/commit/1f1ca51f1f275bb875955c365bb39c4c690a5bd9))

## [swc_core@v86.0.0] - 2026-12-05

### Refactor



- Remove `swc_bundler` and `swc_node_bundler` ([#12874](https://github.com/swc-project/swc/issues/12874)) ([b8e6d73](https://github.com/swc-project/swc/commit/b8e6d7319aa94de2b544c2d648da4d68c7c57ac5))
  - **BREAKING**: Remove `swc_bundler` and `swc_node_bundler` ([#12874](https://github.com/swc-project/swc/issues/12874))

### Ci



- **(publish)** Fix Linux Docker native builds ([#12870](https://github.com/swc-project/swc/issues/12870)) ([31ced5a](https://github.com/swc-project/swc/commit/31ced5ada48db9a6e7ba31213718456e0458716e))


- **(publish)** Fix aarch64 musl linking with zig cc ([#12871](https://github.com/swc-project/swc/issues/12871)) ([b0a8ba1](https://github.com/swc-project/swc/commit/b0a8ba1f1844559501a7c96bb8716d5ebb4381c7))


- **(publish)** Remove CLI binaries from platform package files ([#12872](https://github.com/swc-project/swc/issues/12872)) ([da637c9](https://github.com/swc-project/swc/commit/da637c9ae087e9037e448903d6e398a1de02c378))

## [swc_core@v85.2.1] - 2026-12-04

### Bug Fixes



- **(es/compat)** Lower private brand checks as property checks with `privateFieldsAsProperties` ([#12867](https://github.com/swc-project/swc/issues/12867)) ([3c13f49](https://github.com/swc-project/swc/commit/3c13f49acf8a31dd459aa7e274d35d7b2601e58e))


- **(es/helpers)** Keep helper-level bindings consistent across inlined statements ([#12869](https://github.com/swc-project/swc/issues/12869)) ([675fda0](https://github.com/swc-project/swc/commit/675fda0059eb827adddb95c70820f367d4ecb9ac))

### Performance



- **(es/minifier)** Reduce usage analysis overhead ([#11863](https://github.com/swc-project/swc/issues/11863)) ([cada9e1](https://github.com/swc-project/swc/commit/cada9e14a0660dffa804245fb60e8358387db356))

## [swc_core@v85.2.0] - 2026-12-03

### Bug Fixes



- **(deps)** Update cargo ([#12562](https://github.com/swc-project/swc/issues/12562)) ([06009b6](https://github.com/swc-project/swc/commit/06009b682294fe595dc9bca7d5dea10a8b12207e))


- **(deps)** Update cargo (minor) ([#12465](https://github.com/swc-project/swc/issues/12465)) ([ebf0b29](https://github.com/swc-project/swc/commit/ebf0b29faaa37a76ae9fc83d0609546299ff83f9))


- **(es/base)** Hoist lexical vars in For_Stmt init ([#12841](https://github.com/swc-project/swc/issues/12841)) ([5eca8ae](https://github.com/swc-project/swc/commit/5eca8ae195c8f0fef3c40e3d92aaa381b3f3a620))


- **(es/bundler)** Look up the legacy cache key for carets in tests ([#12852](https://github.com/swc-project/swc/issues/12852)) ([c9f66f6](https://github.com/swc-project/swc/commit/c9f66f6f02d6c807c029c1ea8d053639a1477b08))


- **(es/compat)** Preserve scope of optional chaining temporaries ([#12857](https://github.com/swc-project/swc/issues/12857)) ([b0a2219](https://github.com/swc-project/swc/commit/b0a2219f69cb6d5b0f10749682a534c9e7da90ef))


- **(es/minifier)** Pass `is_arrow` explicitly ([#12861](https://github.com/swc-project/swc/issues/12861)) ([ab75f29](https://github.com/swc-project/swc/commit/ab75f29d47a38b9ad62ec26a2ef512efec5bad13))


- **(es/parser)** Parse JSX elements and fragments as primary expressions ([#12856](https://github.com/swc-project/swc/issues/12856)) ([ae73135](https://github.com/swc-project/swc/commit/ae7313597ba90fc9ce936ce129aa0ef8a9bbbea7))


- **(es/proposal)** Initialize exports after top-level `using` before disposal ([#12837](https://github.com/swc-project/swc/issues/12837)) ([2c6c0ed](https://github.com/swc-project/swc/commit/2c6c0ed19cccc8163ed82129ed91d14fdabc0171))


- **(es/utils)** Consider some string method to be effectful due to Regex ([#12854](https://github.com/swc-project/swc/issues/12854)) ([432dda1](https://github.com/swc-project/swc/commit/432dda111050c658e6b2cade25aee6ce8e8b9a0d))


- **(hstr)** Do not abort when the global store is used during thread teardown ([#12847](https://github.com/swc-project/swc/issues/12847)) ([fe2a2ad](https://github.com/swc-project/swc/commit/fe2a2ad1bacdfd9a36d8713a7ce46de491e52894))

### Features



- **(es/minifier)** Drop unused optional param ([#12816](https://github.com/swc-project/swc/issues/12816)) ([53751d0](https://github.com/swc-project/swc/commit/53751d0140f3f53663eb5fb701066b2ef39a79cf))


- **(es/minifier)** Reduce constructor param ([#12855](https://github.com/swc-project/swc/issues/12855)) ([3385364](https://github.com/swc-project/swc/commit/3385364c51c1364f55042a267f3278951ff1fa8c))

### Miscellaneous Tasks



- **(deps)** Update dependency @ast-grep/napi to v0.51.3 ([#12858](https://github.com/swc-project/swc/issues/12858)) ([fe2d7d9](https://github.com/swc-project/swc/commit/fe2d7d93aef6137485b9f160422795fec2959235))


- **(deps)** Update npm ([#12859](https://github.com/swc-project/swc/issues/12859)) ([21ef54a](https://github.com/swc-project/swc/commit/21ef54a5bf2b4d616df0c61ce134c9d3e81b9432))


- **(deps)** Update actions ([#12464](https://github.com/swc-project/swc/issues/12464)) ([7505563](https://github.com/swc-project/swc/commit/7505563f4a9a71c3e0efb4755a88d61fa0d62485))

### Performance



- Speed up swc_ecma_codegen JsWriter hot path ([#11870](https://github.com/swc-project/swc/issues/11870)) ([8da05e3](https://github.com/swc-project/swc/commit/8da05e3a3d0b89d24faf9dc2b5f127d8b448d52b))

## [swc_core@v85.1.1] - 2026-11-24

### Bug Fixes



- **(es/error-reporters)** Do not abort on a label past column 65536 ([#12831](https://github.com/swc-project/swc/issues/12831)) ([fff386d](https://github.com/swc-project/swc/commit/fff386d639b5d83d356c355eb1de050faa9b1d62))


- **(es/minifier)** Preserve more `instanceof` ([#12846](https://github.com/swc-project/swc/issues/12846)) ([8a06e89](https://github.com/swc-project/swc/commit/8a06e899c595e948a0bcf52e1d8c8501b34a26bc))

### Features



- **(hstr)** Export `drop_global_atom_store` ([#12845](https://github.com/swc-project/swc/issues/12845)) ([1ad4873](https://github.com/swc-project/swc/commit/1ad4873db5e93bc4942e36f22a2d694f49919b3b))

## [swc_core@v85.1.0] - 2026-11-23

### Bug Fixes



- **(es)** Keep the call on a `new` expression without arguments ([#12812](https://github.com/swc-project/swc/issues/12812)) ([9123ee4](https://github.com/swc-project/swc/commit/9123ee4d9b7f433e6c71c10a0552f5495f4379ca))


- **(es/minifer)** Consider `in` and `instanceof` to be effectful ([#12829](https://github.com/swc-project/swc/issues/12829)) ([bb9233a](https://github.com/swc-project/swc/commit/bb9233afad43a635afdfd7b86a9919029ca9afc6))


- **(es/parser)** Intern literal raw text in the lexer atom store ([#12840](https://github.com/swc-project/swc/issues/12840)) ([36249d6](https://github.com/swc-project/swc/commit/36249d6f58cfa854329f18b4ff463e6e536eb9cf))


- **(es/preset-env)** Lower the regexp `v` flag and modifiers ([#12811](https://github.com/swc-project/swc/issues/12811)) ([769d496](https://github.com/swc-project/swc/commit/769d496f2f91ac93b9e99120d3ef710462fb2af4))


- **(es/preset-env)** Lower object rest when destructuring is lowered ([#12836](https://github.com/swc-project/swc/issues/12836)) ([2a60ae2](https://github.com/swc-project/swc/commit/2a60ae29725803db6eaf1b5514553daa6ece3409))


- **(es/react-compiler)** Keep JSX text character references as written ([#12820](https://github.com/swc-project/swc/issues/12820)) ([f957c42](https://github.com/swc-project/swc/commit/f957c42424d4375fab4c42fe53c7e953ec7ee7e2))

### Documentation



- **(es/minifier)** Document that Terser fixture inputs are read-only ([#12830](https://github.com/swc-project/swc/issues/12830)) ([a95b896](https://github.com/swc-project/swc/commit/a95b89673abe1fa757b9f6366897b2fd501b6efd))


- Require tests, especially execution tests, for correctness ([#12827](https://github.com/swc-project/swc/issues/12827)) ([0514306](https://github.com/swc-project/swc/commit/0514306ce60d5316281f5e442ff7a03818109722))


- Require reading crate-level AGENTS.md files ([#12838](https://github.com/swc-project/swc/issues/12838)) ([b61e685](https://github.com/swc-project/swc/commit/b61e68506b745819fce69289e8e33c2885fc0e80))

### Miscellaneous Tasks



- **(deps)** Fix cargo-deny advisory failures on main ([#12834](https://github.com/swc-project/swc/issues/12834)) ([7209ab2](https://github.com/swc-project/swc/commit/7209ab2e36808a912bab84ccc6dd0caeb0c06224))

## [swc_core@v85.0.0] - 2026-11-20

### Bug Fixes



- **(deps)** Update npm ([#12458](https://github.com/swc-project/swc/issues/12458)) ([49c4bb2](https://github.com/swc-project/swc/commit/49c4bb202b43fb64db4caba8924994c2575fef95))


- **(es/parser)** Make `size_of_error` test pass on 32-bit targets ([#12814](https://github.com/swc-project/swc/issues/12814)) ([efe4714](https://github.com/swc-project/swc/commit/efe4714566ce0623f97676bf70e1914f1fb19ced))


- **(es/react-compiler)** Use the forked React Compiler crates to emit source maps for compiled functions ([#12817](https://github.com/swc-project/swc/issues/12817)) ([4d97e09](https://github.com/swc-project/swc/commit/4d97e092511b399c1d8ce3b9e6a17e5ca267a85e))
  - **BREAKING**: Use the forked React Compiler crates to emit source maps for compiled functions ([#12817](https://github.com/swc-project/swc/issues/12817))

### Documentation



- Require one logical change per pull request ([#12804](https://github.com/swc-project/swc/issues/12804)) ([ff39440](https://github.com/swc-project/swc/commit/ff3944085af7e8a773bfb7c2e532cea8bdbc2114))

### Features



- **(es/react-compiler)** Expose `validateExhaustiveMemoizationDependencies` and `validateHooksUsage` ([#12808](https://github.com/swc-project/swc/issues/12808)) ([9f77a01](https://github.com/swc-project/swc/commit/9f77a01bea4e3868307387421080cfeccfaa0f64))
  - **BREAKING**: Expose `validateExhaustiveMemoizationDependencies` and `validateHooksUsage` ([#12808](https://github.com/swc-project/swc/issues/12808))

### Miscellaneous Tasks



- **(deps)** Fix cargo-deny advisory failures ([#12806](https://github.com/swc-project/swc/issues/12806)) ([f18abb7](https://github.com/swc-project/swc/commit/f18abb7642d9254f85cb48784bee43eaf6ca98e8))


- **(deps)** Update rust to nightly-2026-10-08 ([#12470](https://github.com/swc-project/swc/issues/12470)) ([5b7f7a9](https://github.com/swc-project/swc/commit/5b7f7a9fd2cbf1216522404da7905a16f6ccd297))

### Performance



- Disable all unnecessary `default-features` ([#11208](https://github.com/swc-project/swc/issues/11208)) ([3771f82](https://github.com/swc-project/swc/commit/3771f82934f075eca2a40914ed97efd1885b4133))

### Testing



- **(cli)** Wait for rebuilt output in watch source map test ([#12805](https://github.com/swc-project/swc/issues/12805)) ([0057ead](https://github.com/swc-project/swc/commit/0057ead404130597605ac1ecfb3763fc710a431d))

## [swc_core@v84.2.0] - 2026-11-18

### Bug Fixes



- **(es/minifier)** Use `IS_FN_LOCAL` to detect captured IIFE params in loops ([#12793](https://github.com/swc-project/swc/issues/12793)) ([518ef6d](https://github.com/swc-project/swc/commit/518ef6dda38136f2e1f28df4660df25095d95c3b))


- **(es/minifier)** Preserve object spread in seq ([#12733](https://github.com/swc-project/swc/issues/12733)) ([f9a5c46](https://github.com/swc-project/swc/commit/f9a5c465ebbe06e49a7a9faa9c8f00f311c5cc34))


- **(es/minifier)** Drop unused classes that mutate their own properties ([#12800](https://github.com/swc-project/swc/issues/12800)) ([52efb5c](https://github.com/swc-project/swc/commit/52efb5cb2c50c8348a7dc54ed42aeb35c675009a))


- **(es/parser)** Avoid exponential speculative parsing ([#12737](https://github.com/swc-project/swc/issues/12737)) ([ae51bea](https://github.com/swc-project/swc/commit/ae51beaf305e42aab03ab46cf8a248956338d18f))

## [swc_core@v84.1.2] - 2026-11-16

### Bug Fixes



- **(build)** Preserve POSIX PATH when applying Rust fixes ([#12796](https://github.com/swc-project/swc/issues/12796)) ([44f74e6](https://github.com/swc-project/swc/commit/44f74e6cf23e26f618e66f3602214d002b71c431))


- **(es/codegen)** Use `Lrc` in `JsWriter` unit tests ([#12792](https://github.com/swc-project/swc/issues/12792)) ([70f5f64](https://github.com/swc-project/swc/commit/70f5f6483f7f544dd4f375b4493dbd157aecaee4))


- **(es/hygiene)** Keep own names of function and class expressions ([#12784](https://github.com/swc-project/swc/issues/12784)) ([eff20d0](https://github.com/swc-project/swc/commit/eff20d077e31605e773924abf1f4da3965308d7f))


- **(es/minifier)** Keep IIFEs that declare preserved names ([#12781](https://github.com/swc-project/swc/issues/12781)) ([f499751](https://github.com/swc-project/swc/commit/f4997513a58e0a65061c0bbdac60a89485e5a33b))


- **(es/minifier)** Reserve kept class names when mangling ([#12782](https://github.com/swc-project/swc/issues/12782)) ([58a29e1](https://github.com/swc-project/swc/commit/58a29e1ef664306501843ad34d7d81d29d766348))


- **(es/minifier)** Preserve unresolved shorthand property reads ([#12774](https://github.com/swc-project/swc/issues/12774)) ([3b21d58](https://github.com/swc-project/swc/commit/3b21d58dcc87f9dda7225234f98950fef2f7277f))

### Performance



- **(bindings)** Prefer enabled zstd compression for Btrfs native addons ([#12739](https://github.com/swc-project/swc/issues/12739)) ([06ee434](https://github.com/swc-project/swc/commit/06ee4346efa52b2d80bdb99e48101830e17376df))

### Refactor



- **(es/hygiene)** Fix typo in the analyzer_and_collector module name ([#12789](https://github.com/swc-project/swc/issues/12789)) ([7cb75f9](https://github.com/swc-project/swc/commit/7cb75f96392a89100c5d53dbcbf9340a96fe0dbb))


- **(es/minifier)** Check nested `var` declarations in `can_inline_fn_stmt` without a visitor ([#12783](https://github.com/swc-project/swc/issues/12783)) ([496cb67](https://github.com/swc-project/swc/commit/496cb67293629c6aedeb496aa3e979e859e05bd0))

### Ci



- Ask closed PR authors not to post unnecessary comments ([#12786](https://github.com/swc-project/swc/issues/12786)) ([df1c018](https://github.com/swc-project/swc/commit/df1c01862bbe6d4e11f7f367c093d412a66ea740))


- Cache Clippy builds and fix Rust during local builds ([#12794](https://github.com/swc-project/swc/issues/12794)) ([72e60d9](https://github.com/swc-project/swc/commit/72e60d96b4e86e60ff55d99da994746fec52fa7b))

## [swc_core@v84.1.1] - 2026-11-14

### Bug Fixes



- **(es/codegen)** Map synthesized `)` and `}` to the span end ([#12776](https://github.com/swc-project/swc/issues/12776)) ([3036794](https://github.com/swc-project/swc/commit/30367941c0ea464cb9dcb3a630c5e24c358e8110))


- **(es/minifier)** Keep IIFE in a loop when a nested statement declares a `var` ([#12779](https://github.com/swc-project/swc/issues/12779)) ([51b551a](https://github.com/swc-project/swc/commit/51b551aab52a7e945fdb07841aa110d5c3962545))

### Documentation



- Remove stale `bindings/Cargo.toml` references from patch-project script ([#12777](https://github.com/swc-project/swc/issues/12777)) ([0e837e4](https://github.com/swc-project/swc/commit/0e837e4d08362d2a0b2682497897a238a31b30d2))


- Document where to file encountered and found bugs ([#12778](https://github.com/swc-project/swc/issues/12778)) ([73ae06b](https://github.com/swc-project/swc/commit/73ae06b10cdb9e693995e4c358fe5e405ac05b8a))

## [swc_core@v84.1.0] - 2026-11-13

### Bug Fixes



- **(es/compat)** Write back loop variables assigned inside closures ([#12731](https://github.com/swc-project/swc/issues/12731)) ([0bd2b2e](https://github.com/swc-project/swc/commit/0bd2b2e94a020234753ff262c7f283169cc0dc1a))


- **(es/minifier)** Preserve class self-references with keep_classnames ([#12768](https://github.com/swc-project/swc/issues/12768)) ([1bc54da](https://github.com/swc-project/swc/commit/1bc54da8fa8c83b4d2e6999f3561dea1a7f8576e))


- **(es/module)** Resolve `jsc.paths` fallback targets against `baseUrl` ([#12726](https://github.com/swc-project/swc/issues/12726)) ([22ad2dd](https://github.com/swc-project/swc/commit/22ad2dd1b4ba6dcf5c45c90176bd0642d7f12a66))


- **(es/parser)** Fix Flow nullable postfix precedence and inline interface heritage ([#12758](https://github.com/swc-project/swc/issues/12758)) ([6d32ea3](https://github.com/swc-project/swc/commit/6d32ea3191d0b3a79ab2e6384493d2069dbdbc7b))


- **(es/parser)** Parse Flow mapped members in any position and validate setter arity ([#12763](https://github.com/swc-project/swc/issues/12763)) ([3599256](https://github.com/swc-project/swc/commit/359925622d5bbda28b7dd90f3416880c3e78efb9))


- **(es/parser)** Keep identifier-led Flow anonymous signature param types ([#12761](https://github.com/swc-project/swc/issues/12761)) ([1cb882a](https://github.com/swc-project/swc/commit/1cb882a1e8f6b623f5eaa05c8a87d5ca893f9a34))


- **(es/parser)** Propagate JSX child parse errors ([#12757](https://github.com/swc-project/swc/issues/12757)) ([39557a2](https://github.com/swc-project/swc/commit/39557a2fb24e873d0812ec280a76c169ad040c14))


- **(es/preset-env)** Lower duplicate named capturing groups ([#12728](https://github.com/swc-project/swc/issues/12728)) ([981f642](https://github.com/swc-project/swc/commit/981f642ae21ed40e41d82e610cb1b4c64403898b))

### Documentation



- Require Priority and Effort fields for swc-ai-issues issues ([#12769](https://github.com/swc-project/swc/issues/12769)) ([73205c4](https://github.com/swc-project/swc/commit/73205c4af52c204db6ec49438a9d8cbe001087b4))

### Performance



- **(bindings)** 8–10% smaller addons, 11–12% less decode time, 29.4 MB less compression-table memory ([#12740](https://github.com/swc-project/swc/issues/12740)) ([d875d0f](https://github.com/swc-project/swc/commit/d875d0f5615eb63a3b759ee93f96f17a1ed083c9))

## [swc_core@v84.0.3] - 2026-11-10

### Bug Fixes



- **(cli)** Emit `.d.mts` and `.d.cts` declarations for `.mjs` and `.cjs` outputs ([#12729](https://github.com/swc-project/swc/issues/12729)) ([5603485](https://github.com/swc-project/swc/commit/5603485e70afd66a673e34c795be5f3416c36e4a))


- **(es/minifier)** Preserve live import snapshots ([#12734](https://github.com/swc-project/swc/issues/12734)) ([ae66922](https://github.com/swc-project/swc/commit/ae66922a9d6eb5d53edce299c64fdfb664ec1e5f))


- **(es/module)** Map CommonJS `require` callee to the import specifier ([#12730](https://github.com/swc-project/swc/issues/12730)) ([a5afa66](https://github.com/swc-project/swc/commit/a5afa6640724054f9276dc4dc6d3d9576df20da0))


- **(es/parser)** Allow private brand checks in Flow mode ([#12752](https://github.com/swc-project/swc/issues/12752)) ([f7843e7](https://github.com/swc-project/swc/commit/f7843e7a1ad1defc893b1f745f3ef1ada3300fdf))


- **(es/parser)** Export `TokenFlags` from `unstable` ([#12751](https://github.com/swc-project/swc/issues/12751)) ([7561d56](https://github.com/swc-project/swc/commit/7561d56c5e1d97859591fe5c127dbe35c7e4509c))


- **(es/parser)** Allow top-level `for await` in Flow modules ([#12750](https://github.com/swc-project/swc/issues/12750)) ([6f4454d](https://github.com/swc-project/swc/commit/6f4454dd2a7d3cdb5c955779cfbc58b3d41f75a0))


- **(es/parser)** Parse private brand checks after `yield` ([#12754](https://github.com/swc-project/swc/issues/12754)) ([573388e](https://github.com/swc-project/swc/commit/573388e682250fa5ac449ce76f8fc04db2eae1da))


- **(es/typescript)** Enable `isolated-dts` for CLI and bindings ([#12727](https://github.com/swc-project/swc/issues/12727)) ([6982cfc](https://github.com/swc-project/swc/commit/6982cfcd86da8b6b7a15c443f2f91d9aa66d3287))

### Documentation



- Route bulk AI-found issues to swc-ai-issues ([#12716](https://github.com/swc-project/swc/issues/12716)) ([181e615](https://github.com/swc-project/swc/commit/181e61575b1ebd3cec7a98f24b822aa45d31149a))

### Features



- **(es/minifier)** Remove more trailing returns with values known to be undefined ([#12723](https://github.com/swc-project/swc/issues/12723)) ([9f4e228](https://github.com/swc-project/swc/commit/9f4e228c4df86803f867e73793d3a26bd5f78c73))

### Performance



- **(es/minifier)** Skip merging declarations that can't be inlined ([#12725](https://github.com/swc-project/swc/issues/12725)) ([08d1df3](https://github.com/swc-project/swc/commit/08d1df3a85648e41c083e3d55f7373e911a721de))


- **(es/minifier)** Avoid repeated simplification of unused values ([#12736](https://github.com/swc-project/swc/issues/12736)) ([3e89d83](https://github.com/swc-project/swc/commit/3e89d83e4193febd1274f22b86de68bd8ad3c1eb))

### Ci



- Retry wasm-pack downloads in WASM tests ([#12732](https://github.com/swc-project/swc/issues/12732)) ([c8d37f1](https://github.com/swc-project/swc/commit/c8d37f173207e7f8d7e2bc029a10d9babe95ed44))


- Allow jdalton in the Individuals group ([#12746](https://github.com/swc-project/swc/issues/12746)) ([615ac77](https://github.com/swc-project/swc/commit/615ac77bee6b68540182e5794a01ca11b22fe276))

## [swc_core@v84.0.2] - 2026-11-06

### Bug Fixes



- **(es/minifier)** Preserve `this` and inferred names in sequence expressions ([#12693](https://github.com/swc-project/swc/issues/12693)) ([21ee2a3](https://github.com/swc-project/swc/commit/21ee2a362eeb705fe85600af462071986b74871d))


- **(es/minifier)** Drop unused callbacks passed to empty functions ([#12684](https://github.com/swc-project/swc/issues/12684)) ([a696b54](https://github.com/swc-project/swc/commit/a696b54e968291dfa15620880b1621058358a15e))

### Ci



- Allow LingyuCoder in the Rspack group ([#12685](https://github.com/swc-project/swc/issues/12685)) ([be15e4b](https://github.com/swc-project/swc/commit/be15e4b756b61c64c00f6bb4d03d71aae1cd2d2f))

## [swc_core@v84.0.1] - 2026-11-05

### Bug Fixes



- **(ci)** Break the publish dependency cycle and guard it in CI ([#12681](https://github.com/swc-project/swc/issues/12681)) ([3ad7952](https://github.com/swc-project/swc/commit/3ad7952d41f6ee568ce1e7084a44e2b6aafa3752))


- **(es/minifier)** Stop checking fn param for ref ([#12675](https://github.com/swc-project/swc/issues/12675)) ([811a2af](https://github.com/swc-project/swc/commit/811a2afd4da7b871b020d5b65ceb977e865a7d3c))


- **(sourcemap)** Preserve sources without embedded content when flattening ([#12680](https://github.com/swc-project/swc/issues/12680)) ([c7661e6](https://github.com/swc-project/swc/commit/c7661e6694bbb857fbb5a65cbced7eef2ee9e900))

## [swc_core@v84.0.0] - 2026-11-05

### Miscellaneous Tasks



- **(es/preset-env)** Upgrade browserslist-rs to 0.22.0 ([#12678](https://github.com/swc-project/swc/issues/12678)) ([c5ad386](https://github.com/swc-project/swc/commit/c5ad386b65b9607a53c4626244c66d10bccbccaa))

### Testing



- **(compat)** Organize transform fixtures ([#12673](https://github.com/swc-project/swc/issues/12673)) ([141d766](https://github.com/swc-project/swc/commit/141d7660a43b771c65d994113a6e5930987b5e18))


- **(swc)** Unify compiler test pipelines and reorganize transform fixtures ([#12676](https://github.com/swc-project/swc/issues/12676)) ([07924c4](https://github.com/swc-project/swc/commit/07924c4ba13d6cf84c2d421e75d0241ade551b6f))


- **(typescript)** Organize transform fixtures ([#12667](https://github.com/swc-project/swc/issues/12667)) ([f29153b](https://github.com/swc-project/swc/commit/f29153beb5d08c2f9fa2a99a8e674dc1b6138c24))

### Ci



- Migrate `swc-bot` credentials to the `swc-project-bot` GitHub App ([#12665](https://github.com/swc-project/swc/issues/12665)) ([0362db5](https://github.com/swc-project/swc/commit/0362db559699defdcac653a167bdd46c78b30d1b))

## [swc_core@v83.1.1] - 2026-11-03

### Bug Fixes



- **(es/typescript)** Move minified semantic tests to `swc` to break the publish dependency cycle ([#12663](https://github.com/swc-project/swc/issues/12663)) ([fd3d637](https://github.com/swc-project/swc/commit/fd3d637d99e6a64923143911bb942a3834128e55))

### Refactor



- **(es/transforms/react)** Organize transform tests as fixtures ([#12662](https://github.com/swc-project/swc/issues/12662)) ([a8c949e](https://github.com/swc-project/swc/commit/a8c949e59bcf7929f4da5e4901d8ea1ae073f883))

## [swc_core@v83.1.0] - 2026-11-03

### Bug Fixes



- **(ci)** Install rustfmt before tagging releases ([#12632](https://github.com/swc-project/swc/issues/12632)) ([99fe404](https://github.com/swc-project/swc/commit/99fe404a46687fd8e6314df471d8135874dd6042))


- **(deps)** Update Wasmtime and zstd for security advisories ([#12638](https://github.com/swc-project/swc/issues/12638)) ([1e1266f](https://github.com/swc-project/swc/commit/1e1266fb24076781ecab0dac6830c967b2f18f55))


- **(es/fixer)** Preserve the parentheses of string literal statements so they do not become directives ([#12633](https://github.com/swc-project/swc/issues/12633)) ([75848ac](https://github.com/swc-project/swc/commit/75848acc40ea51b8409ac57b97f2d7fbbc2a3bdd))


- **(es/minifier)** Fold never-assigned variables in conditions ([#12650](https://github.com/swc-project/swc/issues/12650)) ([77429a4](https://github.com/swc-project/swc/commit/77429a48f4487bda076d4c30e3ac902c32b26add))


- **(es/minifier)** Do not reassociate inexact float multiplications ([#12657](https://github.com/swc-project/swc/issues/12657)) ([5f28be2](https://github.com/swc-project/swc/commit/5f28be21eb862bb5112c69311ba5d1b6acec9008))


- **(es/regexp)** Fix unicode property escape expansion for `v` and bare `\P{...}` ([#12651](https://github.com/swc-project/swc/issues/12651)) ([dcad8b9](https://github.com/swc-project/swc/commit/dcad8b976e4490582d40dfb446c995434e9c2e61))


- **(es/typescript)** Fix merged namespace bindings and enum evaluation ([#12455](https://github.com/swc-project/swc/issues/12455)) ([c902730](https://github.com/swc-project/swc/commit/c90273048abcc904cf7cc3177fb10a0fd624c316))


- **(testing)** Ignore hidden ancestors of the workspace in `unignore_fixture` ([#12652](https://github.com/swc-project/swc/issues/12652)) ([42b480d](https://github.com/swc-project/swc/commit/42b480d55b0b7d1855b601b79053b5a7e393a5ed))

### Miscellaneous Tasks



- **(deps)** Update node.js to v26 ([#12645](https://github.com/swc-project/swc/issues/12645)) ([25a2c8e](https://github.com/swc-project/swc/commit/25a2c8e00c47d68aecff02b251d929b8207d3e7c))

### Performance



- **(es/transforms)** Avoid refcount contention on atom!("arguments") in renamer and DCE ([#12661](https://github.com/swc-project/swc/issues/12661)) ([92e96b8](https://github.com/swc-project/swc/commit/92e96b8141d35832df59d6fe493b5453f7a39c85))

### Testing



- **(swc)** Make the `issue_622` source map test rerunnable ([#12653](https://github.com/swc-project/swc/issues/12653)) ([df92140](https://github.com/swc-project/swc/commit/df92140f29834b85473ec3b4aabb614a74805503))


- **(swc)** Keep `pnpm-lock.yaml` unchanged when exec tests install helpers ([#12655](https://github.com/swc-project/swc/issues/12655)) ([182578e](https://github.com/swc-project/swc/commit/182578ee568ce5609c3c4b55a77e4ab82fd3ae1f))


- **(swc)** Make stack trace tests independent of the Node.js version ([#12654](https://github.com/swc-project/swc/issues/12654)) ([b8c7ce9](https://github.com/swc-project/swc/commit/b8c7ce9dc0763280fa7b2d48a1bbf9dfaf740678))

### Ci



- Install rustfmt for automatic crate releases ([#12630](https://github.com/swc-project/swc/issues/12630)) ([fe53f07](https://github.com/swc-project/swc/commit/fe53f073aff5125d77663d6ec1d3814b29ee1a8b))


- Use Node 22 for Windows x86 release builds ([#12636](https://github.com/swc-project/swc/issues/12636)) ([577713d](https://github.com/swc-project/swc/commit/577713dd71d18d356cfcab20352dcc27c2e00ff0))

## [swc_core@v83.0.0] - 2026-10-30

### Bug Fixes



- **(deps)** Update cargo (major) ([#12460](https://github.com/swc-project/swc/issues/12460)) ([78f73b7](https://github.com/swc-project/swc/commit/78f73b783a66463aa42938d3b2bd7e6e4b2edab2))


- **(deps)** Update npm ([#12461](https://github.com/swc-project/swc/issues/12461)) ([56f4407](https://github.com/swc-project/swc/commit/56f4407325fbda4f13e6db43232881c19d748707))


- **(es/codegen)** Escape inline script markers in regex literals ([#12614](https://github.com/swc-project/swc/issues/12614)) ([9167d30](https://github.com/swc-project/swc/commit/9167d300d13e420cb17331a1ecd4ea3d6f64ef1c))


- **(es/helpers)** Convert Map and Set values to arrays ([#12616](https://github.com/swc-project/swc/issues/12616)) ([aa3782b](https://github.com/swc-project/swc/commit/aa3782b0d44c710b68a816f9a08ba54e74c830e5))


- **(es/minifier)** Mark variables assigned in a member object as accessed and mutated ([#12543](https://github.com/swc-project/swc/issues/12543)) ([72bd6ce](https://github.com/swc-project/swc/commit/72bd6ce0264ea029a33b73bdef09d461ff6bfbab))


- **(es/minifier)** Avoid capturing outer references in lexical loops ([#12608](https://github.com/swc-project/swc/issues/12608)) ([3ba25f0](https://github.com/swc-project/swc/commit/3ba25f026ddc60808a7b3b23a8700322ec20e3da))


- **(es/minifier)** Preserve rest arg iterator ([#12604](https://github.com/swc-project/swc/issues/12604)) ([ea41a23](https://github.com/swc-project/swc/commit/ea41a2362b187696c1ba119c7f5879b536790bdb))


- **(es/minifier)** Avoid duplicate preserved class bindings ([#12607](https://github.com/swc-project/swc/issues/12607)) ([aa970df](https://github.com/swc-project/swc/commit/aa970dfaed81f2191ab98933e0022f6a4c41918e))


- **(es/minifier)** Track assignment aliases in member objects ([#12621](https://github.com/swc-project/swc/issues/12621)) ([f5b0340](https://github.com/swc-project/swc/commit/f5b03404dadec65457125369c028b12e3d15f042))


- **(es/minifier)** Treat spread arguments of pure calls as side effects ([#12585](https://github.com/swc-project/swc/issues/12585)) ([ce4860f](https://github.com/swc-project/swc/commit/ce4860f43ccf9b87096861903988c58f179ab8cf))


- **(es/minifier)** Store IIFE arg inline into Finalizer ([#12624](https://github.com/swc-project/swc/issues/12624)) ([f8a996a](https://github.com/swc-project/swc/commit/f8a996ae34a3a97c768fd17cb06adb05163eddd4))


- **(node)** Allow DELETE grants on native cache volume roots ([#12609](https://github.com/swc-project/swc/issues/12609)) ([716f129](https://github.com/swc-project/swc/commit/716f129053b99b478c0f8c5bd8f107323662d968))


- **(node)** Restrict cache DELETE exemption to filesystem roots ([#12610](https://github.com/swc-project/swc/issues/12610)) ([38250cb](https://github.com/swc-project/swc/commit/38250cb4dccd7914d03f02e91f4fe6235f0dec71))

### Documentation



- **(es/minifier)** Inline documented semantic assumptions ([#12627](https://github.com/swc-project/swc/issues/12627)) ([929778b](https://github.com/swc-project/swc/commit/929778b1ad3f22a6e4f3a5de168dda26b3c24f17))


- Add CodSpeed sponsor logo to README ([#12590](https://github.com/swc-project/swc/issues/12590)) ([9c5b1df](https://github.com/swc-project/swc/commit/9c5b1df49152de69cf239ad96f08dc0ad5ca89a0))


- Require co-author credit for issue authors ([#12622](https://github.com/swc-project/swc/issues/12622)) ([3bc6b7f](https://github.com/swc-project/swc/commit/3bc6b7f0bf504bbc457bd5cbe1dffb85bca80dff))

### Miscellaneous Tasks



- **(deps)** Update actions ([#12459](https://github.com/swc-project/swc/issues/12459)) ([7eafc65](https://github.com/swc-project/swc/commit/7eafc656ab2d4b131ed3f0b8a0e210a79d46e9f3))

### Ci



- Require changesets for crate changes ([#12583](https://github.com/swc-project/swc/issues/12583)) ([ee2cd8a](https://github.com/swc-project/swc/commit/ee2cd8a10c1d022c13ffeda53fc6b984abca12b8))


- Install rustfmt for manual crate releases ([#12629](https://github.com/swc-project/swc/issues/12629)) ([9d626be](https://github.com/swc-project/swc/commit/9d626be2e8af6e00832868e86263de05a4433c09))

## [swc_core@v82.2.0] - 2026-10-21

### Bug Fixes



- **(es/minifier)** Release utils API required by registry builds ([#12582](https://github.com/swc-project/swc/issues/12582)) ([b5a52b9](https://github.com/swc-project/swc/commit/b5a52b9a9d4b7f8c3e38628167e937037d831860))

## [swc_core@v82.1.2] - 2026-10-21

### Bug Fixes



- **(es/codegen)** Emit space after div if rhs starts with a regex ([#12544](https://github.com/swc-project/swc/issues/12544)) ([dddf716](https://github.com/swc-project/swc/commit/dddf7168a086ab1b98461071a1fa63215a08e8ab))


- **(es/codegen)** Preserve optional call type arguments ([#12549](https://github.com/swc-project/swc/issues/12549)) ([f7bef4d](https://github.com/swc-project/swc/commit/f7bef4daaf6e38e40991088120165260eb1f51d3))


- **(es/fixer)** Preserve TypeScript operand grouping ([#12539](https://github.com/swc-project/swc/issues/12539)) ([7c4a214](https://github.com/swc-project/swc/commit/7c4a21418c1a5df95e8eccb7a4d125460c44e92a))


- **(es/fixer)** Avoid panicking on recovered parenthesized assignment targets ([#12551](https://github.com/swc-project/swc/issues/12551)) ([ec34371](https://github.com/swc-project/swc/commit/ec34371a49973bf076ccd8e489e7bed730e7cef6))


- **(es/fixer)** Preserve optional chain boundaries ([#12550](https://github.com/swc-project/swc/issues/12550)) ([01d5630](https://github.com/swc-project/swc/commit/01d5630d40e939de3a1b4f5b83ed9918eaa0948e))


- **(es/fixer)** Wrap function declarations in sloppy-mode loop bodies ([#12567](https://github.com/swc-project/swc/issues/12567)) ([76ff943](https://github.com/swc-project/swc/commit/76ff943b6380be9176be3983863e4d6899fafd01))


- **(es/minifier)** Preserve rest array identity when its reference runs more than once ([#12546](https://github.com/swc-project/swc/issues/12546)) ([4768dbe](https://github.com/swc-project/swc/commit/4768dbe091a6706a009d2e9c08950cacba107d55))


- **(es/minifier)** Keep `trimLeft` and `trimRight` on string literals ([#12574](https://github.com/swc-project/swc/issues/12574)) ([663ffb0](https://github.com/swc-project/swc/commit/663ffb0c36c83e276b3fba4db3b917aee24033dc))


- **(es/minifier)** Keep directive prologue when merging if returns ([#12580](https://github.com/swc-project/swc/issues/12580)) ([fd0edaf](https://github.com/swc-project/swc/commit/fd0edaff3484beb2293eac47e8e8126b41825f60))


- **(es/minifier)** Preserve new async and generator ([#12558](https://github.com/swc-project/swc/issues/12558)) ([8f06994](https://github.com/swc-project/swc/commit/8f06994bbe4e1770f54e8e1213535205529a986c))


- **(es/parser)** Do not treat optional get/set fields as accessors ([#12559](https://github.com/swc-project/swc/issues/12559)) ([a2fedec](https://github.com/swc-project/swc/commit/a2fedece141de509f81ca5187f0b2236507ac832))


- **(es/parser)** Recover non-entity expressions in TypeScript heritage clauses ([#12552](https://github.com/swc-project/swc/issues/12552)) ([48586cb](https://github.com/swc-project/swc/commit/48586cb8cf850bd6d4666fd2d53df64af058452e))


- **(native)** Allow unmapped overflow owners in Linux cache ancestors ([#12547](https://github.com/swc-project/swc/issues/12547)) ([8ce7daa](https://github.com/swc-project/swc/commit/8ce7daa2cd0a304c02c9bd66399a6c74dbe651dc))


- **(ts/fast-strip)** Preserve runtime boundaries during type erasure ([#12575](https://github.com/swc-project/swc/issues/12575)) ([ccdc3c1](https://github.com/swc-project/swc/commit/ccdc3c12eb1179ff3a07ccfea0829a624617d935))

### Features



- **(es/minifier)** Implement more rules for if-break ([#12561](https://github.com/swc-project/swc/issues/12561)) ([644f85a](https://github.com/swc-project/swc/commit/644f85aa7f4c4bf70c2711054217894621c558cc))

### Testing



- **(es/transforms)** Isolate transform timing from AST cloning ([#12540](https://github.com/swc-project/swc/issues/12540)) ([63ee4aa](https://github.com/swc-project/swc/commit/63ee4aad6baf566cd6ba0fcce74f8ff226a2d8cb))

## [swc_core@v82.1.1] - 2026-10-15

### Bug Fixes



- **(es/parser)** Align TypeScript expression lookahead ([#12535](https://github.com/swc-project/swc/issues/12535)) ([7ef5966](https://github.com/swc-project/swc/commit/7ef5966233bf90cd662bb6b45b2826cc1fb28c99))


- **(native-addon)** Use ProgramData after unsafe Windows profile caches ([#12534](https://github.com/swc-project/swc/issues/12534)) ([47394b8](https://github.com/swc-project/swc/commit/47394b851f73489672016f30a24806f6edd74946))


- **(react-compiler)** Preserve intrinsic JSX tags during binding renames ([#12536](https://github.com/swc-project/swc/issues/12536)) ([c25e42e](https://github.com/swc-project/swc/commit/c25e42eba9028dc297f5c1953c37e6314ea3bb87))

### Ci



- Allow jimmyhmiller in the Next.js group ([#12532](https://github.com/swc-project/swc/issues/12532)) ([346a025](https://github.com/swc-project/swc/commit/346a025cd7738762442c99f9582c9dcee0f46b1c))


- Ignore unreachable ruzstd advisory in Wasmer ([#12533](https://github.com/swc-project/swc/issues/12533)) ([1a55a5b](https://github.com/swc-project/swc/commit/1a55a5b1449e56d84e9312ac956acceb2aae241d))


- Remove empty contributor changeset ([#12537](https://github.com/swc-project/swc/issues/12537)) ([3986d88](https://github.com/swc-project/swc/commit/3986d882324577a58eae94e66c0fe2c2afa77778))

## [swc_core@v82.1.0] - 2026-10-13

### Bug Fixes



- **(es/codegen)** Disambiguate TSX generic arrows ([#12505](https://github.com/swc-project/swc/issues/12505)) ([2c9d198](https://github.com/swc-project/swc/commit/2c9d19813f05b74a704db9c40ce985e1d5b43d65))


- **(es/codegen)** Preserve non-null token boundaries ([#12504](https://github.com/swc-project/swc/issues/12504)) ([410ae3a](https://github.com/swc-project/swc/commit/410ae3a0750e2d218eaabc2686d29f08b1e20482))


- **(es/codegen)** Parenthesize typed arrow parameters ([#12503](https://github.com/swc-project/swc/issues/12503)) ([aa1ffd6](https://github.com/swc-project/swc/commit/aa1ffd682fa211f006b47588da6c2da3c1bf8abe))


- **(es/codegen)** Preserve TypeScript token boundaries ([#12523](https://github.com/swc-project/swc/issues/12523)) ([9f36ae0](https://github.com/swc-project/swc/commit/9f36ae0b999c727900649518220adb2f4f8a1ac1))


- **(es/compat)** Scope private access modes to each member ([#12526](https://github.com/swc-project/swc/issues/12526)) ([c0e3fa1](https://github.com/swc-project/swc/commit/c0e3fa13fd664634fc662087f3920e628c1a8001))


- **(es/fixer)** Preserve TypeScript expression grouping ([#12518](https://github.com/swc-project/swc/issues/12518)) ([b9d3f8f](https://github.com/swc-project/swc/commit/b9d3f8fb383b385035dea2f48f258ff9eb04a062))


- **(es/minifier)** Bound literal expressions copied by the sequential inliner ([#12521](https://github.com/swc-project/swc/issues/12521)) ([60c700f](https://github.com/swc-project/swc/commit/60c700f2eeb600973b2547b2d3d28ac22ef8e9f7))


- **(es/parser)** Isolate enum await context ([#12506](https://github.com/swc-project/swc/issues/12506)) ([b789495](https://github.com/swc-project/swc/commit/b7894951bee205f85e498d36fcd0b20f14015f93))


- **(es/parser)** Allow await function names in async arrow parameters ([#12517](https://github.com/swc-project/swc/issues/12517)) ([0827541](https://github.com/swc-project/swc/commit/08275410814e2922683d671125ade1c603de7067))


- **(es/parser)** Preserve invalid JSX numeric entities as literal text ([#12524](https://github.com/swc-project/swc/issues/12524)) ([31b5fb9](https://github.com/swc-project/swc/commit/31b5fb9ae6e6769dc02d857fc1ea8eeb76b5a051))


- **(es/parser)** Allow namespace await identifiers ([#12507](https://github.com/swc-project/swc/issues/12507)) ([3daa5dc](https://github.com/swc-project/swc/commit/3daa5dcce773a2994ff7f52d9ef72fdd7fec67ee))

### Documentation



- Prohibit references to issue-linked PRs and external SWC forks ([#12513](https://github.com/swc-project/swc/issues/12513)) ([5092a16](https://github.com/swc-project/swc/commit/5092a16cef14093df987a37334bb3253db4649e0))

### Features



- **(es/minifier)** Inline async function used only once ([#12416](https://github.com/swc-project/swc/issues/12416)) ([b9b2ebe](https://github.com/swc-project/swc/commit/b9b2ebe1bb3623bd5219726d592d1968fbc8b4a1))

### Performance



- **(es/parser)** Streamline numeric separator stripping ([#12515](https://github.com/swc-project/swc/issues/12515)) ([220a82c](https://github.com/swc-project/swc/commit/220a82ccc9d4412a3aa2094d72ffa43eb337c786))


- **(hstr)** Allow Atom::as_str to inline across crates ([#12522](https://github.com/swc-project/swc/issues/12522)) ([c07290b](https://github.com/swc-project/swc/commit/c07290bb931df2a415649bd1fbda86b312426034))

### Ci



- Allow vjeux as a React contributor ([#12520](https://github.com/swc-project/swc/issues/12520)) ([4e8ee99](https://github.com/swc-project/swc/commit/4e8ee99048e304d2908844eb5aa2ebb38f80bc87))

## [swc_core@v82.0.2] - 2026-10-11

### Bug Fixes



- **(bindings)** Fall back to a safe cache root on Unix ([#12500](https://github.com/swc-project/swc/issues/12500)) ([2125403](https://github.com/swc-project/swc/commit/2125403ad6c5cb7b8329852f5f84b797ede99146))


- **(es/minifier)** Check decl for side effect ([#12501](https://github.com/swc-project/swc/issues/12501)) ([6841927](https://github.com/swc-project/swc/commit/6841927dd3b72b51b7deaa238d88df9ce0f3fb9f))

## [swc_core@v82.0.1] - 2026-10-11

### Bug Fixes



- **(ci)** Match Rust's z10 baseline in s390x release builds ([#12489](https://github.com/swc-project/swc/issues/12489)) ([b96f92f](https://github.com/swc-project/swc/commit/b96f92fa6ddafac71133185c7c760855f27b6ed6))


- **(ci)** Raise native addon MSRV to Rust 1.85 ([#12491](https://github.com/swc-project/swc/issues/12491)) ([54a2324](https://github.com/swc-project/swc/commit/54a232401c81a3c97851128b92904b5b0308c4b4))


- **(ci)** Repair empty crate release changeset ([#12499](https://github.com/swc-project/swc/issues/12499)) ([6bf5f8c](https://github.com/swc-project/swc/commit/6bf5f8cf38e005fd03c2a4bc49d9021432033695))

### Features



- **(es/codegen)** Support configurable output indentation ([#12490](https://github.com/swc-project/swc/issues/12490)) ([2058335](https://github.com/swc-project/swc/commit/2058335cad1883d55956b3f3c0a895494041ffc6))
  - **BREAKING**: support configurable output indentation ([#12490](https://github.com/swc-project/swc/issues/12490))

## [swc_core@v82.0.0] - 2026-10-06

### Bug Fixes



- **(bindings)** Fall back to a secure Windows profile cache ([#12452](https://github.com/swc-project/swc/issues/12452)) ([2c0fb89](https://github.com/swc-project/swc/commit/2c0fb896611f5b9d462886db9d8089813a99a4a6))


- **(bindings)** Allow opting out of Unix cache root security checks ([#12469](https://github.com/swc-project/swc/issues/12469)) ([e87fa40](https://github.com/swc-project/swc/commit/e87fa401933d6c27e5b14f26d9c3381cccc53cdc))


- **(ci)** Run main CodSpeed benchmarks after policy skips ([1b6d869](https://github.com/swc-project/swc/commit/1b6d869ec415609664a06150df8ec4d614fdb3f8))


- **(cli)** Resolve out-dir source map paths relative to output ([#12481](https://github.com/swc-project/swc/issues/12481)) ([717914f](https://github.com/swc-project/swc/commit/717914f88f4f19caa1dd93e971628acb4bd608d1))


- **(deps)** Update cargo ([#10278](https://github.com/swc-project/swc/issues/10278)) ([fc7a9e2](https://github.com/swc-project/swc/commit/fc7a9e2c159409d97ae0647534a9b9cdefb6eaed))


- **(es/compat)** Preserve consecutive loop labels ([#12472](https://github.com/swc-project/swc/issues/12472)) ([28c3370](https://github.com/swc-project/swc/commit/28c33708dc691a64358255b5aec02f1c7eb62cdf))


- **(es/estree)** Fix AST roundtrip bugs and implement missing conversions ([#12440](https://github.com/swc-project/swc/issues/12440)) ([898b592](https://github.com/swc-project/swc/commit/898b5926d17b86e14262437b90ca37b043adecda))
  - **BREAKING**: fix AST roundtrip bugs and implement missing conversions ([#12440](https://github.com/swc-project/swc/issues/12440))


- **(es/fixer)** Preserve parentheses in JSX sequence expressions ([#12485](https://github.com/swc-project/swc/issues/12485)) ([7a36735](https://github.com/swc-project/swc/commit/7a36735f5636e5880cc4030d3b916dd19cedeb9b))


- **(es/preset-env)** Lower for-await in native async functions ([#12414](https://github.com/swc-project/swc/issues/12414)) ([2b3d306](https://github.com/swc-project/swc/commit/2b3d306be5af54033ca69dca8826c7b7a1e1c861))


- **(react-compiler)** Protect long call chains from stack overflow ([#12473](https://github.com/swc-project/swc/issues/12473)) ([a19b101](https://github.com/swc-project/swc/commit/a19b1019b3d58ca5c91552d1b89c6488af6b1740))


- Direct unapproved contributors to open issues ([#12479](https://github.com/swc-project/swc/issues/12479)) ([3fac5ec](https://github.com/swc-project/swc/commit/3fac5ec63d2f396c017e9782d24797f470d3627d))

### Features



- **(ci)** Restrict pull requests to trusted contributors ([#12463](https://github.com/swc-project/swc/issues/12463)) ([ee297d6](https://github.com/swc-project/swc/commit/ee297d6e3680b1c62b30e978da9e4bcb89c1d5d9))

### Miscellaneous Tasks



- **(deps)** Replace dependency babel-eslint with @babel/eslint-parser ^7.11.0 ([#12456](https://github.com/swc-project/swc/issues/12456)) ([a933f98](https://github.com/swc-project/swc/commit/a933f98502309c168f4343843815eecfab6653e4))


- **(deps)** Replace dependency npm-run-all with npm-run-all2 ^5.0.0 ([#12457](https://github.com/swc-project/swc/issues/12457)) ([98e6c6e](https://github.com/swc-project/swc/commit/98e6c6e4f21c9d58a48ef37a16e045e5385fea56))


- **(deps)** Update npm ([#12468](https://github.com/swc-project/swc/issues/12468)) ([7c75e36](https://github.com/swc-project/swc/commit/7c75e364758053454d4fb41157b310c2d74b4c60))

### Performance



- **(es/compat)** Skip empty block-scoping renames ([#12478](https://github.com/swc-project/swc/issues/12478)) ([952db74](https://github.com/swc-project/swc/commit/952db74fa0bbf3f5293153c44fff034e1637f371))


- **(es/parser)** Scan template literals with byte search ([#12474](https://github.com/swc-project/swc/issues/12474)) ([3c46139](https://github.com/swc-project/swc/commit/3c46139b86b27a7b3fefcf7b19ca07a63de9db0a))

### Refactor



- **(es/parser)** Isolate parser state and make grammar parameters explicit ([#12425](https://github.com/swc-project/swc/issues/12425)) ([5898e8a](https://github.com/swc-project/swc/commit/5898e8aba9301d325a7fd395f339c6e27122c80c))

### Ci



- Refresh CodSpeed main baseline ([c19d531](https://github.com/swc-project/swc/commit/c19d53129ea2f3c2f2c1547e6bdd17a10d9e4948))

## [swc_core@v81.0.2] - 2026-09-30

### Bug Fixes



- **(swc_config)** Show why an options object failed to deserialize ([#12441](https://github.com/swc-project/swc/issues/12441)) ([e92460a](https://github.com/swc-project/swc/commit/e92460a18e5694d91fa2039f8516f4907961a45b))

### Performance



- **(node)** Optimize macOS native addon first load ([#12436](https://github.com/swc-project/swc/issues/12436)) ([0b151bf](https://github.com/swc-project/swc/commit/0b151bfab3a4507d65a6f888dfda065bbeb6c297))

### Testing



- **(es/ast)** Add missing ctxt field to jsx_element serde test ([#12439](https://github.com/swc-project/swc/issues/12439)) ([7dc1796](https://github.com/swc-project/swc/commit/7dc1796987ab886b8f86e37e67da2c72aa734017))

## [swc_core@v81.0.1] - 2026-09-29

### Features



- **(es/minifier)** Account for shorthand expansion when inlining ([#12428](https://github.com/swc-project/swc/issues/12428)) ([bd4c573](https://github.com/swc-project/swc/commit/bd4c573affb3eeb6f68ce4a4078645abd64fcce2))

## [swc_core@v81.0.0] - 2026-09-27

### Bug Fixes



- **(es/minifier)** Avoid inline arrow with this when used as arg ([#12409](https://github.com/swc-project/swc/issues/12409)) ([9de48a0](https://github.com/swc-project/swc/commit/9de48a01e5d5dddb2dc286221bc7e155d4e8c81e))


- **(es/parser)** Parse optional renamed Flow component parameters ([#12410](https://github.com/swc-project/swc/issues/12410)) ([1dea7a6](https://github.com/swc-project/swc/commit/1dea7a6ec8e1326f49f381a63b1b11932047d54a))


- **(html/minifier)** Preserve adjacent script elements ([#12411](https://github.com/swc-project/swc/issues/12411)) ([aea189d](https://github.com/swc-project/swc/commit/aea189db3a34f8b8c40bca71a0f02780e3131c16))


- **(html/parser)** Preserve customizable select markup ([#12413](https://github.com/swc-project/swc/issues/12413)) ([86d40bd](https://github.com/swc-project/swc/commit/86d40bdd5bec8e673e57bdd0ae0421eef6ef0a9f))


- **(node)** Repair native release verification and cache handling ([#12415](https://github.com/swc-project/swc/issues/12415)) ([2b292c8](https://github.com/swc-project/swc/commit/2b292c804347ce83dde75cc3431d1faa592554e4))

### Revert



- **(es/minifier)** Revert #12384 ([#12419](https://github.com/swc-project/swc/issues/12419)) ([763cc20](https://github.com/swc-project/swc/commit/763cc20be690560793ab51c1b7a9014a1e0dfc81))

## [swc_core@v80.0.1] - 2026-09-23

### Bug Fixes



- **(bindings)** Detect macOS ACLs with supported APIs ([#12391](https://github.com/swc-project/swc/issues/12391)) ([a73ea68](https://github.com/swc-project/swc/commit/a73ea68fe2e8cc4d06f95b27dc240d848a41b816))


- **(es/lexer)** Stop iteration when input is exhausted ([#12388](https://github.com/swc-project/swc/issues/12388)) ([c392686](https://github.com/swc-project/swc/commit/c392686e98fcefc861c47e79fc15158c760738e1))


- **(es/minifier)** Preserve destructuring patterns with PURE-annotated initializers ([#12386](https://github.com/swc-project/swc/issues/12386)) ([6ee2384](https://github.com/swc-project/swc/commit/6ee238450e1fd17f24faf5f47dba63d396149921))


- **(es/minifier)** Mark properties assigned through destructuring targets as mutated ([#12398](https://github.com/swc-project/swc/issues/12398)) ([42e4f7e](https://github.com/swc-project/swc/commit/42e4f7e98b2c78d708a5b85c7e29365fdce2b213))


- **(es/minifier)** Keep function and class declarations whose self-reference is dropped ([#12401](https://github.com/swc-project/swc/issues/12401)) ([cd25b14](https://github.com/swc-project/swc/commit/cd25b1466a608b20b90312b18c1a5c9086673c33))


- **(es/parser)** Support leading pipes in Flow match patterns ([#12393](https://github.com/swc-project/swc/issues/12393)) ([3c381f4](https://github.com/swc-project/swc/commit/3c381f4f3ba62185410c5e37f0d7f3d00372530d))


- **(es/parser)** Allow escaped keywords as property names ([#12358](https://github.com/swc-project/swc/issues/12358)) ([478aaee](https://github.com/swc-project/swc/commit/478aaeefab89206fd25f2fd1b5c41213dd7435d6))


- **(nodejs)** Complete Amaro REPL support APIs ([#12395](https://github.com/swc-project/swc/issues/12395)) ([4b42cd5](https://github.com/swc-project/swc/commit/4b42cd59d7ceaa194a1ef0bdbbb30f12a02ac992))

### Performance



- **(swc_core)** Deduplicate ICU dependencies ([#12385](https://github.com/swc-project/swc/issues/12385)) ([53cb564](https://github.com/swc-project/swc/commit/53cb564071ad55bfbdbefc3804fe454e814c4563))

### Refactor



- **(es/minifier)** Dead code ([#12392](https://github.com/swc-project/swc/issues/12392)) ([bbdc059](https://github.com/swc-project/swc/commit/bbdc059047416ae1584e91249c17bbe9054a48c3))

## [swc_core@v80.0.0] - 2026-09-17

### Bug Fixes



- **(binding/node)** Return an error when a file cannot be read instead of panicking ([#12379](https://github.com/swc-project/swc/issues/12379)) ([d342acd](https://github.com/swc-project/swc/commit/d342acdd4d73c69f1f12b4b9963c20b28815045c))


- **(es/compat)** Preserve array rest when lowering nested object rest ([#12352](https://github.com/swc-project/swc/issues/12352)) ([9348083](https://github.com/swc-project/swc/commit/93480832352270aeae2624c1729867fd84c11c39))


- **(es/minifier)** Do not merge sequences across array spreads ([#12375](https://github.com/swc-project/swc/issues/12375)) ([f145dfe](https://github.com/swc-project/swc/commit/f145dfe1dd92c0b1315ef26ee595cc83aa0ce34c))


- **(es/parser)** Accept valid declare readonly field initializers ([#12363](https://github.com/swc-project/swc/issues/12363)) ([3668176](https://github.com/swc-project/swc/commit/366817647cf0da46cc296a77b2feca6a1882d733))


- **(es/parser)** Preserve elisions in arrow binding patterns ([#12366](https://github.com/swc-project/swc/issues/12366)) ([3b3689a](https://github.com/swc-project/swc/commit/3b3689a599bf129a7657228d4bdda47a3aef26b5))


- **(es/parser)** Isolate constructor function contexts ([#12367](https://github.com/swc-project/swc/issues/12367)) ([7954b2d](https://github.com/swc-project/swc/commit/7954b2d0a0cb8ac4712e83c0a20ec983dae014e2))


- **(es/parser)** Correctly round non-decimal numeric literals ([#12370](https://github.com/swc-project/swc/issues/12370)) ([7636d01](https://github.com/swc-project/swc/commit/7636d01be520c245d70323e8a9adb762fb9305ce))


- **(es/parser)** Allow string import and export names after type ([#12371](https://github.com/swc-project/swc/issues/12371)) ([baf0ba6](https://github.com/swc-project/swc/commit/baf0ba6ee4c033760a2a55280c379767d3ff5ae3))


- **(es/parser)** Preserve type references named asserts before line breaks ([#12372](https://github.com/swc-project/swc/issues/12372)) ([1f12e7f](https://github.com/swc-project/swc/commit/1f12e7f7acf144395bd097483886d34121fcf881))


- **(es/parser)** Recognize named optional and rest tuple elements ([#12368](https://github.com/swc-project/swc/issues/12368)) ([476ba33](https://github.com/swc-project/swc/commit/476ba3384ed3d1453fae9a1b0d83918a25c3e4fa))


- **(hstr)** Avoid panic in Wtf8::starts_with ([#12383](https://github.com/swc-project/swc/issues/12383)) ([3ae4e24](https://github.com/swc-project/swc/commit/3ae4e24165303cb64609268cc1e3ec967aedfbe0))


- Correct quoted package name in changeset ([#12387](https://github.com/swc-project/swc/issues/12387)) ([55ffd3e](https://github.com/swc-project/swc/commit/55ffd3e272be7798bf9c83acee7897110222d118))

### Features



- **(es/minifier)** Honor `/*#__PURE__*/` on property reads and destructuring patterns ([#12384](https://github.com/swc-project/swc/issues/12384)) ([43f4fdb](https://github.com/swc-project/swc/commit/43f4fdb583e7205adb3f0c60218705077d86dd7d))

### Miscellaneous Tasks



- **(deps)** Eliminate unnecessary dependencies ([#12377](https://github.com/swc-project/swc/issues/12377)) ([f517d5a](https://github.com/swc-project/swc/commit/f517d5ade9d2094e25238d95f21dada81b288f65))


- **(es/ast)** Fix typo ([#12376](https://github.com/swc-project/swc/issues/12376)) ([96c0927](https://github.com/swc-project/swc/commit/96c0927d72e48d4c25e70ea5769d54df36ad3841))

### Performance



- **(es/preset-env)** Reduce binary size with browserslist deflate ([#12381](https://github.com/swc-project/swc/issues/12381)) ([81e0d7d](https://github.com/swc-project/swc/commit/81e0d7d4119a1e45c1750621e8c54558089a5d9b))

## [swc_core@v78.0.3] - 2026-09-14

### Bug Fixes



- **(es/parser)** Respect line breaks after `declare` ([#12353](https://github.com/swc-project/swc/issues/12353)) ([fe1dfad](https://github.com/swc-project/swc/commit/fe1dfadac8cdea99d52d9bcae1a509a28d426363))


- **(es/parser)** Parse optional generator methods ([#12355](https://github.com/swc-project/swc/issues/12355)) ([0b33a30](https://github.com/swc-project/swc/commit/0b33a30b6cfd602a173900d388260c9b1fbab7c6))


- **(es/parser)** Allow line breaks before import attributes ([#12356](https://github.com/swc-project/swc/issues/12356)) ([6684de3](https://github.com/swc-project/swc/commit/6684de3b06f101636b2e3dd6ec5d21c11ca74d9b))


- **(es/parser)** Allow await identifiers in explicit Script parsing ([#12364](https://github.com/swc-project/swc/issues/12364)) ([a2db32d](https://github.com/swc-project/swc/commit/a2db32d65fa1097a40ae5663a3da8aea98cd70b1))


- **(es/parser)** Respect line breaks before definite assignment assertions ([#12362](https://github.com/swc-project/swc/issues/12362)) ([505766f](https://github.com/swc-project/swc/commit/505766fdc62e969257d7d17e37e9d631d1766e35))


- **(es/parser)** Restore strict context after classes ([#12361](https://github.com/swc-project/swc/issues/12361)) ([0cb1a67](https://github.com/swc-project/swc/commit/0cb1a675aeb9294114579ff6fd55cf9ef91bf62b))


- **(es/parser)** Reset static block context for nested declarations ([#12360](https://github.com/swc-project/swc/issues/12360)) ([e3a33ab](https://github.com/swc-project/swc/commit/e3a33ab99abec735211a65a7fadf249cc2d04a84))


- **(es/parser)** Allow eval and arguments in ambient function declarations ([#12359](https://github.com/swc-project/swc/issues/12359)) ([21b0cba](https://github.com/swc-project/swc/commit/21b0cbafbb744eff936293193e9862b4d2ac6ed0))


- **(es/parser)** Parse static constructor methods in JavaScript ([#12357](https://github.com/swc-project/swc/issues/12357)) ([98f718f](https://github.com/swc-project/swc/commit/98f718f99d42aaf11b3a8e162ed3b00bb7f8fdf3))


- **(es/parser)** Allow of bindings in await using loops ([#12354](https://github.com/swc-project/swc/issues/12354)) ([c7f40bb](https://github.com/swc-project/swc/commit/c7f40bb260b39863c55d815c7b65e66543fc0e83))

### Features



- **(bindings)** Gate native npm releases on verified carriers ([#12292](https://github.com/swc-project/swc/issues/12292)) ([556044f](https://github.com/swc-project/swc/commit/556044f4af6738005b546163b3384378c5969298))

### Testing



- **(es/transforms)** Remove export-default-from benchmark ([#12350](https://github.com/swc-project/swc/issues/12350)) ([5a2096f](https://github.com/swc-project/swc/commit/5a2096ff7d256aa651ddae20d8172b4870c70a70))

## [swc_core@v78.0.2] - 2026-09-12

### Bug Fixes



- **(es)** Decode template raw values when cooked is missing ([#12347](https://github.com/swc-project/swc/issues/12347)) ([7898152](https://github.com/swc-project/swc/commit/78981525cb1256c3f69a22984b42b5f04b6e51dc))


- **(es/minifier)** Preserve let initialization when dropping unused variables ([#12345](https://github.com/swc-project/swc/issues/12345)) ([2ea13bf](https://github.com/swc-project/swc/commit/2ea13bf64310f0739a783806421b0eed7f52f520))

### Documentation



- **(es/minifier)** Clarify semantic preservation policy ([#12349](https://github.com/swc-project/swc/issues/12349)) ([ff6a3c3](https://github.com/swc-project/swc/commit/ff6a3c3b198d0d31a5e3a84dc0bf41542be534da))

### Performance



- **(es/transforms)** Skip script traversal in export-default-from ([#12348](https://github.com/swc-project/swc/issues/12348)) ([f37ce70](https://github.com/swc-project/swc/commit/f37ce705d2dce729fe4448dded8ce9a1f700ad3c))

### Refactor



- **(es/minifier)** Remove useless helpers ([#12343](https://github.com/swc-project/swc/issues/12343)) ([14bfa36](https://github.com/swc-project/swc/commit/14bfa3676e8ca475fba6e2622c5193fd72eac9a7))

## [swc_core@v78.0.1] - 2026-09-11

### Bug Fixes



- **(es/codegen)** Minify unicode escapes in template literals ([#12284](https://github.com/swc-project/swc/issues/12284)) ([76ef91c](https://github.com/swc-project/swc/commit/76ef91c5d324e059f3097b08bc35520a64093f24))


- **(es/codegen)** Separate generic type assertion openers ([#12340](https://github.com/swc-project/swc/issues/12340)) ([8948dac](https://github.com/swc-project/swc/commit/8948dac4d4b9598a4a77ff61c884358d0d06a9e8))


- **(es/minifier)** Check eval and arguments usage in var define scope ([#12174](https://github.com/swc-project/swc/issues/12174)) ([5d1aa16](https://github.com/swc-project/swc/commit/5d1aa161d9532f074c4dc3a70e249162250cec36))


- **(es/minifier)** Drop unused object pattern defaults ([#12176](https://github.com/swc-project/swc/issues/12176)) ([76ac4bd](https://github.com/swc-project/swc/commit/76ac4bdd8574aaec63e5e9c8cae54814153f8e48))


- **(es/minifier)** Preserve Array spread arity ([#12237](https://github.com/swc-project/swc/issues/12237)) ([cfbef85](https://github.com/swc-project/swc/commit/cfbef857b442d1ab4f1257afaab9a9292346bdf8))


- **(es/minifier)** Preserve holes in array joins ([#12242](https://github.com/swc-project/swc/issues/12242)) ([7eca515](https://github.com/swc-project/swc/commit/7eca5154640f60dd63d8073efd3bfae8ad178d0d))


- **(es/minifier)** Preserve catch return before finally ([#12232](https://github.com/swc-project/swc/issues/12232)) ([191b951](https://github.com/swc-project/swc/commit/191b95170ce6543af291f9ec7c497243a78bfc64))


- **(es/minifier)** Skip prototype setters in Object.keys ([#12249](https://github.com/swc-project/swc/issues/12249)) ([8953ee3](https://github.com/swc-project/swc/commit/8953ee37a6803bf22a11bc54ac51ecfbe85a4dad))


- **(es/minifier)** Guard static helper evaluation ([#12247](https://github.com/swc-project/swc/issues/12247)) ([f154b61](https://github.com/swc-project/swc/commit/f154b61208c3767ffd809b86773e2cbad94f2c10))


- **(es/minifier)** Preserve string import names ([#12245](https://github.com/swc-project/swc/issues/12245)) ([b23c5ed](https://github.com/swc-project/swc/commit/b23c5ed2fa314f3c605502f453cc2c93482f600e))


- **(es/minifier)** Preserve unsigned shift coercion ([#12260](https://github.com/swc-project/swc/issues/12260)) ([e0f3f4e](https://github.com/swc-project/swc/commit/e0f3f4eb6ca111c1246e9e8841b2c994d1c3f333))


- **(es/minifier)** Fold missing codePointAt to undefined ([#12230](https://github.com/swc-project/swc/issues/12230)) ([052592a](https://github.com/swc-project/swc/commit/052592a6acff30f6d8102de696915d72c9a1f223))


- **(es/minifier)** Fold local deletes to false ([#12231](https://github.com/swc-project/swc/issues/12231)) ([dcbcf93](https://github.com/swc-project/swc/commit/dcbcf93781c95e9c26cb0276e4ce635aa4774a23))


- **(es/minifier)** Preserve Function.length arity ([#12251](https://github.com/swc-project/swc/issues/12251)) ([753db8c](https://github.com/swc-project/swc/commit/753db8c34ff2e64bc1d20e474955a38e9f11ca29))


- **(es/minifier)** Preserve rest RegExp identity ([#12238](https://github.com/swc-project/swc/issues/12238)) ([4a73df1](https://github.com/swc-project/swc/commit/4a73df199f6205e7c9cd2a217cdd0a95a7b52053))


- **(es/minifier)** Preserve lexical method defaults ([#12239](https://github.com/swc-project/swc/issues/12239)) ([7446da9](https://github.com/swc-project/swc/commit/7446da9da2e1d38eb3983124ddfdeb574b58656a))


- **(es/minifier)** Preserve arguments after IIFE spreads ([#12243](https://github.com/swc-project/swc/issues/12243)) ([924d225](https://github.com/swc-project/swc/commit/924d2250689a8a4b2ebfdbf82610b1d6377f62d9))


- **(es/minifier)** Preserve string method arguments ([#12234](https://github.com/swc-project/swc/issues/12234)) ([0d377f1](https://github.com/swc-project/swc/commit/0d377f1dad47808e99848e3231e38db6bf79feb6))


- **(es/minifier)** Preserve optional-chain continuation throws ([#12261](https://github.com/swc-project/swc/issues/12261)) ([c5f381b](https://github.com/swc-project/swc/commit/c5f381b3a66795aec4aebeb98e7f5616f0252f13))


- **(es/minifier)** Preserve constant switch test effects ([#12252](https://github.com/swc-project/swc/issues/12252)) ([ca1f943](https://github.com/swc-project/swc/commit/ca1f943495b8e62ed1e94ff937b4ef31b04303c3))


- **(es/minifier)** Preserve shadowed undefined yield values ([#12272](https://github.com/swc-project/swc/issues/12272)) ([00da5c1](https://github.com/swc-project/swc/commit/00da5c1d5ec7379213b20e4a82db661a4919fa44))


- **(es/minifier)** Retain unsafe Symbol call arguments ([#12248](https://github.com/swc-project/swc/issues/12248)) ([2611085](https://github.com/swc-project/swc/commit/2611085c57d669f0adbe483a3d8ed6a948540282))


- **(es/minifier)** Guard similar if merges ([#12262](https://github.com/swc-project/swc/issues/12262)) ([e608832](https://github.com/swc-project/swc/commit/e608832c9d9ec38642e690a820ffc31e9fcdcb85))


- **(es/minifier)** Preserve conditional assignment target order ([#12253](https://github.com/swc-project/swc/issues/12253)) ([5d703f0](https://github.com/swc-project/swc/commit/5d703f056a05d06ef906d91ac46ce603b415ec6e))


- **(es/minifier)** Preserve Set and Map iteration ([#12254](https://github.com/swc-project/swc/issues/12254)) ([c28b95f](https://github.com/swc-project/swc/commit/c28b95f0fe32ca0a156402e243ee12b007512c6c))


- **(es/minifier)** Preserve sequence IIFE argument evaluation ([#12258](https://github.com/swc-project/swc/issues/12258)) ([c8eec79](https://github.com/swc-project/swc/commit/c8eec7920501f37d564df17be77b7130a9846ea0))


- **(es/minifier)** Respect global defs root bindings ([#12266](https://github.com/swc-project/swc/issues/12266)) ([107af6a](https://github.com/swc-project/swc/commit/107af6a32f554f4cfdde39c61329fbdfba56d8c9))


- **(es/minifier)** Format toExponential compatibly ([#12257](https://github.com/swc-project/swc/issues/12257)) ([62d8b28](https://github.com/swc-project/swc/commit/62d8b28a71f5f32b2638526c306799fa38943c59))


- **(es/minifier)** Preserve tiny toPrecision calls ([#12246](https://github.com/swc-project/swc/issues/12246)) ([d64acad](https://github.com/swc-project/swc/commit/d64acad31b4ff1e7ad5a7c96d3223dd7591c69aa))


- **(es/minifier)** Preserve async IIFE return values ([#12269](https://github.com/swc-project/swc/issues/12269)) ([3119b07](https://github.com/swc-project/swc/commit/3119b07e536747f728b3afbb50c9f70c1fcd6537))


- **(es/minifier)** Retain rest params in dynamic scopes ([#12264](https://github.com/swc-project/swc/issues/12264)) ([e222efd](https://github.com/swc-project/swc/commit/e222efddbc87cfc47edcaa142751ef6aede6476e))


- **(es/minifier)** Safely hoist property callees ([#12183](https://github.com/swc-project/swc/issues/12183)) ([df3f7ab](https://github.com/swc-project/swc/commit/df3f7abb9e719bf7b949d442d0a97e63f5163b53))


- **(es/minifier)** Preserve catch assignments before finally ([#12259](https://github.com/swc-project/swc/issues/12259)) ([7a2ca6e](https://github.com/swc-project/swc/commit/7a2ca6ef973c2759674256b01b3ed1689ac53af6))


- **(es/minifier)** Preserve delete operand effects ([#12244](https://github.com/swc-project/swc/issues/12244)) ([d8631aa](https://github.com/swc-project/swc/commit/d8631aae18f0bab0e01f69daff8407035d5715f1))


- **(es/minifier)** Preserve unary comparison evaluation order ([#12275](https://github.com/swc-project/swc/issues/12275)) ([440fd7f](https://github.com/swc-project/swc/commit/440fd7fb065b823c303f6a9ebb697999e17d3527))


- **(es/minifier)** Preserve branches when collapsing assignments ([#12280](https://github.com/swc-project/swc/issues/12280)) ([0239111](https://github.com/swc-project/swc/commit/02391118a058128502d2b2fdddbdcedec96bb797))


- **(es/minifier)** Preserve empty array assignments ([#12250](https://github.com/swc-project/swc/issues/12250)) ([20e9c5f](https://github.com/swc-project/swc/commit/20e9c5fcf8708e09d4c6abf625d1676f851b22a5))


- **(es/minifier)** Preserve empty IIFE parameter effects ([#12268](https://github.com/swc-project/swc/issues/12268)) ([c8a2657](https://github.com/swc-project/swc/commit/c8a2657f9feb65c364bf42f58875a98fb75ebab4))


- **(es/minifier)** Preserve empty join coercion ([#12240](https://github.com/swc-project/swc/issues/12240)) ([a5bd592](https://github.com/swc-project/swc/commit/a5bd5924c14e702b995cdbb6581a9ecf4098df5a))


- **(es/minifier)** Preserve empty object destructuring errors ([#12276](https://github.com/swc-project/swc/issues/12276)) ([246e615](https://github.com/swc-project/swc/commit/246e6156ca14eaa07243ac8d9aa994c91c95cf3d))


- **(es/minifier)** Deduplicate folded Object.keys ([#12263](https://github.com/swc-project/swc/issues/12263)) ([c652537](https://github.com/swc-project/swc/commit/c6525371903780552d4e5ac1d32e36c6143a6b58))


- **(es/minifier)** Preserve finalizer breaks in switches ([#12330](https://github.com/swc-project/swc/issues/12330)) ([1156952](https://github.com/swc-project/swc/commit/1156952f67e339de7f9d3954643c71eb63cf76fb))


- **(es/minifier)** Preserve strict equality for repeated calls ([#12320](https://github.com/swc-project/swc/issues/12320)) ([2755d73](https://github.com/swc-project/swc/commit/2755d73f966a8bbdd9d0ce5305c2e76f1a9308ca))


- **(es/minifier)** Preserve class scope in if-return negation ([#12319](https://github.com/swc-project/swc/issues/12319)) ([f568ff2](https://github.com/swc-project/swc/commit/f568ff2fefe8bb76f2d5bbc19cdd946c045ad11b))


- **(es/minifier)** Preserve function expression names ([#12318](https://github.com/swc-project/swc/issues/12318)) ([9ee8686](https://github.com/swc-project/swc/commit/9ee8686d1ccdd73266624fc307e341643a3076cc))


- **(es/minifier)** Preserve finalizer completions ([#12325](https://github.com/swc-project/swc/issues/12325)) ([eddbd18](https://github.com/swc-project/swc/commit/eddbd18f95ba20186ed9583e7a3d1226947b5781))


- **(es/minifier)** Evaluate String.raw templates with raw quasis ([#12322](https://github.com/swc-project/swc/issues/12322)) ([5f49135](https://github.com/swc-project/swc/commit/5f49135c02699ec3c4b0626bc8f3c10b26e9e3a5))


- **(es/minifier)** Preserve returns in finalizers ([#12324](https://github.com/swc-project/swc/issues/12324)) ([f7894f5](https://github.com/swc-project/swc/commit/f7894f55a84dcd90bc9b0b13b3f02d0a8d8ef96c))


- **(es/minifier)** Scan all adjacent hoist declaration pairs ([#12335](https://github.com/swc-project/swc/issues/12335)) ([c3e2d35](https://github.com/swc-project/swc/commit/c3e2d3528a3d694b02c404740014144ccbe6e777))


- **(es/minifier)** Preserve reassigned arguments access ([#12235](https://github.com/swc-project/swc/issues/12235)) ([5f02d02](https://github.com/swc-project/swc/commit/5f02d02b935626ec03b445116d92e39dd911d8b2))


- **(es/minifier)** Preserve switch fallthrough cases ([#12328](https://github.com/swc-project/swc/issues/12328)) ([fe41cd5](https://github.com/swc-project/swc/commit/fe41cd5c4435f9b3f84b772af78cc7eaefa4a51a))


- **(es/minifier)** Preserve lone surrogate template values ([#12329](https://github.com/swc-project/swc/issues/12329)) ([ff90d49](https://github.com/swc-project/swc/commit/ff90d49e12947e2c591b8fa882b7bc15328c36b8))


- **(es/minifier)** Preserve spread iteration in unused builtins ([#12334](https://github.com/swc-project/swc/issues/12334)) ([90d449d](https://github.com/swc-project/swc/commit/90d449d8e4ed19846fd594403172b6a9b5c87a58))


- **(es/minifier)** Preserve computed update targets ([#12326](https://github.com/swc-project/swc/issues/12326)) ([22518fc](https://github.com/swc-project/swc/commit/22518fc8c511400bc0c80a30987ce761df7cd699))


- **(es/minifier)** Check class side effect ([#12336](https://github.com/swc-project/swc/issues/12336)) ([397e0b6](https://github.com/swc-project/swc/commit/397e0b6f3e59dbf9f52d3c5656ec317d78528c22))


- **(es/parser)** Reject unicode escapes in RegExp flags ([#12093](https://github.com/swc-project/swc/issues/12093)) ([4f98673](https://github.com/swc-project/swc/commit/4f98673af6270948d36261f41dd3d1eef0992093))


- **(es/parser)** Allow line breaks before enum names ([#12341](https://github.com/swc-project/swc/issues/12341)) ([c594a7c](https://github.com/swc-project/swc/commit/c594a7cd8e99af6f56946b34b86f099d1c8878b3))


- **(es/parser)** Allow ambient rest trailing commas ([#12342](https://github.com/swc-project/swc/issues/12342)) ([9362f19](https://github.com/swc-project/swc/commit/9362f192c96a5381256bd2b9e86fe3bafb0407a0))


- **(es/typescript)** Fold optional-chained enum member reads ([#12179](https://github.com/swc-project/swc/issues/12179)) ([4519330](https://github.com/swc-project/swc/commit/45193304cdf7e0eca7e536d56f4ffc2a00aaf6f7))


- Use Rust changeset package names ([#12283](https://github.com/swc-project/swc/issues/12283)) ([7241d4b](https://github.com/swc-project/swc/commit/7241d4b3cd0f04462101dbd390eee7dd2a916c24))

### Documentation



- **(agents)** Document terser fixture backlog workflow ([#12274](https://github.com/swc-project/swc/issues/12274)) ([07328de](https://github.com/swc-project/swc/commit/07328de0c1c813cdc79aa5a75cfe2aace10f9b07))


- **(es/minifier)** Clarify decorator input and test boundaries ([#12337](https://github.com/swc-project/swc/issues/12337)) ([d8b76cc](https://github.com/swc-project/swc/commit/d8b76cc14ca18a01f9dfcac5cfcce1280a93eff5))

### Features



- **(bindings)** Add private compressed native addon foundation ([#12289](https://github.com/swc-project/swc/issues/12289)) ([2855b5a](https://github.com/swc-project/swc/commit/2855b5a8c1f24d09e69cca1ea80b03c3c55180e4))


- **(es/module)** Support moduleRoot for AMD module IDs ([#11964](https://github.com/swc-project/swc/issues/11964)) ([4b4c135](https://github.com/swc-project/swc/commit/4b4c135ef479287bfc2c489e0214d04a1f4bfedb))

### Refactor



- **(es/minifier)** Simplify constant-false loop guards ([#12293](https://github.com/swc-project/swc/issues/12293)) ([a37d439](https://github.com/swc-project/swc/commit/a37d439e4c403bd56d2ee3a7a9eacdbc1f083568))


- **(es/minifier)** Remove useless helper ([#12286](https://github.com/swc-project/swc/issues/12286)) ([b83aa6a](https://github.com/swc-project/swc/commit/b83aa6a014d2844036e128a196399884333721a3))

### Mod



- **(es/minifier)** Check Map/Set param is array ([#12287](https://github.com/swc-project/swc/issues/12287)) ([d602f58](https://github.com/swc-project/swc/commit/d602f58df03e2c12a0a3dd07de76a46b4c4e04aa))

## [swc_core@v78.0.0] - 2026-09-04

### Bug Fixes



- **(es/decorators)** Drop params from getter replacing decorated private method ([#12161](https://github.com/swc-project/swc/issues/12161)) ([d56f594](https://github.com/swc-project/swc/commit/d56f5943861178b91ff6e718bddb10e997da1a8c))


- **(es/minifier)** Preserve pure annotation ownership ([#12180](https://github.com/swc-project/swc/issues/12180)) ([ec780f9](https://github.com/swc-project/swc/commit/ec780f927369cc81dfa3a1aca73802d7e5885a96))


- **(es/typescript)** Treat const variable references as enum constants ([#12101](https://github.com/swc-project/swc/issues/12101)) ([c523551](https://github.com/swc-project/swc/commit/c5235516340959f703c02d91a79ba40df897eb9c))


- **(swc)** Key optimizer env cache by configured values ([#12166](https://github.com/swc-project/swc/issues/12166)) ([c0b6f12](https://github.com/swc-project/swc/commit/c0b6f12fe4c3b1d0235a64496560941751e21bd8))

### Features



- **(es/minifier)** Evaluate Math.floor, Math.ceil, Math.round and Mat… ([#12117](https://github.com/swc-project/swc/issues/12117)) ([e876e80](https://github.com/swc-project/swc/commit/e876e80f6652d2cc96709678ee8ee213dc06b94e))

### Miscellaneous Tasks



- **(deps)** Ignore unpatched Wasmtime advisory ([#12170](https://github.com/swc-project/swc/issues/12170)) ([5dd7422](https://github.com/swc-project/swc/commit/5dd7422d5bd4e3cdfef14402477f01da662bfe48))

### Refactor



- **(react-compiler)** Use official packages ([#12168](https://github.com/swc-project/swc/issues/12168)) ([6d34fe7](https://github.com/swc-project/swc/commit/6d34fe730c1410849210d5e7186331b08c93f2d6))

### Ci



- Tag published misc npm packages ([#12173](https://github.com/swc-project/swc/issues/12173)) ([a789691](https://github.com/swc-project/swc/commit/a7896914a2c72c618f28e726b49e658e010eefc6))

## [swc_core@v77.1.2] - 2026-08-27

### Bug Fixes



- **(es/quote)** Restore await parsing ([#12163](https://github.com/swc-project/swc/issues/12163)) ([918f517](https://github.com/swc-project/swc/commit/918f5174a17425cd49c3eedc1e761ebdf1fc3d2e))

## [swc_core@v77.1.1] - 2026-08-26

### Bug Fixes



- **(es/compat)** Preserve for-of var binding scope ([#12158](https://github.com/swc-project/swc/issues/12158)) ([f6d5bd1](https://github.com/swc-project/swc/commit/f6d5bd12bf267dbb2e1551ccacd82b198e6edc6f))


- **(es/minifier)** Preserve do-while control-flow targets ([#12160](https://github.com/swc-project/swc/issues/12160)) ([f62c437](https://github.com/swc-project/swc/commit/f62c437dc2546d8cf3aa8211970f72693a357d0c))

## [swc_core@v77.1.0] - 2026-08-26

### Bug Fixes



- **(es/flow)** Preserve Flow component type semantics ([#12090](https://github.com/swc-project/swc/issues/12090)) ([c8d5b49](https://github.com/swc-project/swc/commit/c8d5b497c4895367b0902bde42b3f6a3fa5b7c24))


- **(es/minifier)** Drop spans of cached `globals` values ([#12129](https://github.com/swc-project/swc/issues/12129)) ([9a306b8](https://github.com/swc-project/swc/commit/9a306b890ac9d4fc8698faf6c55ff95e82983585))


- **(es/minifier)** Preserve effects of returned value calls ([#12140](https://github.com/swc-project/swc/issues/12140)) ([c37b5a9](https://github.com/swc-project/swc/commit/c37b5a954794cf0e4cfa419868899385f067bc05))


- **(es/minifier)** Avoid JSX sequence inlining loop ([#12149](https://github.com/swc-project/swc/issues/12149)) ([4e79b94](https://github.com/swc-project/swc/commit/4e79b94930d7fc21b794f3c480fea4c9f8f8344e))


- **(es/minifier)** Preserve bindings in copied inline arrows ([#12141](https://github.com/swc-project/swc/issues/12141)) ([cf7b5c9](https://github.com/swc-project/swc/commit/cf7b5c96430be5fc5fab4820c6bf75eb53f5c712))


- **(es/parser)** Preserve await grammar boundaries ([#12156](https://github.com/swc-project/swc/issues/12156)) ([c732683](https://github.com/swc-project/swc/commit/c7326832e57d2d3effe9eb1b3c415424ae68bf21))


- **(visit)** Panic on invalid AST paths ([#12154](https://github.com/swc-project/swc/issues/12154)) ([b4d11a9](https://github.com/swc-project/swc/commit/b4d11a99fd79c54486a9466c1477a9eb0e07b443))

### Features



- **(es/parser)** Add opt-in parser-only TSRX lowering ([#12120](https://github.com/swc-project/swc/issues/12120)) ([61ff097](https://github.com/swc-project/swc/commit/61ff097706c3fb0568f92bb6e9b2565d87ce3e4f))

## [swc_core@v77.0.3] - 2026-08-24

### Bug Fixes



- **(es/minifier)** Mark for update and test as executed multiple time ([#12131](https://github.com/swc-project/swc/issues/12131)) ([1260e36](https://github.com/swc-project/swc/commit/1260e362fd9bb15cf93b2d3ce595290c7ff272cf))


- **(es/minifier)** Report for loop var decl as assign ([#12136](https://github.com/swc-project/swc/issues/12136)) ([783bbc2](https://github.com/swc-project/swc/commit/783bbc29c8ccbc7d2dfa73860dd2765ee09d459d))


- **(es/minifier)** Don't replace value-used console.*.bind() calls with undefined ([#12138](https://github.com/swc-project/swc/issues/12138)) ([ed74223](https://github.com/swc-project/swc/commit/ed742230471f5462da9f24a8a4c1566d8fa8ef68))


- **(es/parser)** Retry ambiguous Program parsing ([#12142](https://github.com/swc-project/swc/issues/12142)) ([141a320](https://github.com/swc-project/swc/commit/141a3201322dd3cf1acb317fe1c8889cdeda9358))

### Miscellaneous Tasks



- **(deps)** Upgrade reqwest to 0.12 ([#12144](https://github.com/swc-project/swc/issues/12144)) ([8dd98e4](https://github.com/swc-project/swc/commit/8dd98e45092289eeadf3e3255c9de9323f2944f6))

### Testing



- **(es/minifier)** Update test fixtures ([#12135](https://github.com/swc-project/swc/issues/12135)) ([2f3e88d](https://github.com/swc-project/swc/commit/2f3e88d76b0f18ba50c9ad9085a87d9916aace5f))

### Ci



- Only plan completed issues and merged PRs ([#12133](https://github.com/swc-project/swc/issues/12133)) ([4d9aa8e](https://github.com/swc-project/swc/commit/4d9aa8e3971b21fca583069d3c6d46d1e15e1213))


- Gate jobs with detected changes ([#12147](https://github.com/swc-project/swc/issues/12147)) ([3802924](https://github.com/swc-project/swc/commit/380292485239ad8b19aabdfcc0f77701844f6051))

## [swc_core@v77.0.2] - 2026-08-18

### Bug Fixes



- **(es/minifier)** Preserve for init ([#12121](https://github.com/swc-project/swc/issues/12121)) ([0a1d4de](https://github.com/swc-project/swc/commit/0a1d4de3c6439770aa718b488d87ac9a29d3d92a))


- **(es/react)** Handle apos JSX entities ([#12125](https://github.com/swc-project/swc/issues/12125)) ([d09547f](https://github.com/swc-project/swc/commit/d09547fbd99915d1063e3513d1a99cd9e2aeda7e))

## [swc_core@v77.0.1] - 2026-08-17

### Bug Fixes



- **(es/modules)** Preserve destructuring assignment targets in SystemJS ([#12122](https://github.com/swc-project/swc/issues/12122)) ([557060b](https://github.com/swc-project/swc/commit/557060b72a2138c37a76114a1a2862390246a500))

## [swc_core@v77.0.0] - 2026-08-14

### Bug Fixes



- **(encoding)** Fix incorrect fields count ([#11905](https://github.com/swc-project/swc/issues/11905)) ([6fb4ca1](https://github.com/swc-project/swc/commit/6fb4ca16332f862e71f149f19da55147f12a0c80))
  - **BREAKING**: Fix incorrect fields count ([#11905](https://github.com/swc-project/swc/issues/11905))


- **(es/ast)** Fix panic on JSX surrogate entities ([#11803](https://github.com/swc-project/swc/issues/11803)) ([d21de47](https://github.com/swc-project/swc/commit/d21de4761a5306be015b2b9021fbc3cc9d02f13b))
  - **BREAKING**: fix panic on JSX surrogate entities ([#11803](https://github.com/swc-project/swc/issues/11803))

### Miscellaneous Tasks



- **(deps)** Update lru to 0.18.2 to fix cargo deny ([#12116](https://github.com/swc-project/swc/issues/12116)) ([c9d1da4](https://github.com/swc-project/swc/commit/c9d1da49161d0dc32e3f83387a0c200630f059f2))

### Refactor



- **(es/ast)** Add `body_ctxt` to `Switch` ([#12065](https://github.com/swc-project/swc/issues/12065)) ([bf25ae0](https://github.com/swc-project/swc/commit/bf25ae01aa950185c41edaacfddae644f2ab4581))
  - **BREAKING**: Add `body_ctxt` to `Switch` ([#12065](https://github.com/swc-project/swc/issues/12065))


- **(es/ast)** Split TypeScript this parameters ([#12075](https://github.com/swc-project/swc/issues/12075)) ([1687c0f](https://github.com/swc-project/swc/commit/1687c0fbd2f22c563e02f5f3efa8d5e4f0772e12))
  - **BREAKING**: split TypeScript this parameters ([#12075](https://github.com/swc-project/swc/issues/12075))


- **(es/ast)** Use Function for object accessors ([#12077](https://github.com/swc-project/swc/issues/12077)) ([9ae902e](https://github.com/swc-project/swc/commit/9ae902e3fe9771c75c116546dc36ac90e481c316))
  - **BREAKING**: use Function for object accessors ([#12077](https://github.com/swc-project/swc/issues/12077))


- **(es/ast)** Introduce FunctionBody ([#12096](https://github.com/swc-project/swc/issues/12096)) ([394c7c9](https://github.com/swc-project/swc/commit/394c7c926edd4f779d09ba00612f8b8baab4907a))
  - **BREAKING**: introduce FunctionBody ([#12096](https://github.com/swc-project/swc/issues/12096))

## [swc_core@v76.0.2] - 2026-08-12

### Bug Fixes



- **(es/minifier)** Bound arguments parameter injection ([#12053](https://github.com/swc-project/swc/issues/12053)) ([46d6f41](https://github.com/swc-project/swc/commit/46d6f41ccec6ce9d97baad4e16c1bdc8e24d77db))


- **(react-compiler)** Preserve TypeScript function overload signatures ([#12115](https://github.com/swc-project/swc/issues/12115)) ([a132384](https://github.com/swc-project/swc/commit/a1323843cb3389250eafcf53f027314515aff549))

## [swc_core@v76.0.1] - 2026-08-11

### Bug Fixes



- **(es/minifier)** Remove unused variable initializer cycles ([#12106](https://github.com/swc-project/swc/issues/12106)) ([0421534](https://github.com/swc-project/swc/commit/0421534a522d3c7b4b5aeb71b44751bb8aa90979))

## [swc_core@v76.0.0] - 2026-08-08

### Bug Fixes



- **(es/ast)** Prevent mutable reference escape ([#12088](https://github.com/swc-project/swc/issues/12088)) ([592f559](https://github.com/swc-project/swc/commit/592f559787e62f091cbe5c4c370b2ff30e4abd34))


- **(es/es2015)** Preserve this in static field parameters ([#12085](https://github.com/swc-project/swc/issues/12085)) ([5b758ed](https://github.com/swc-project/swc/commit/5b758ed173292dccf4d97d372a36a4086a820a7c))


- **(es/preset-env)** Lower unsupported async generators ([#12086](https://github.com/swc-project/swc/issues/12086)) ([3a144b1](https://github.com/swc-project/swc/commit/3a144b1caa98d48b0adcb4ca824ee7c22ad7f702))


- **(hstr)** Avoid references to uninitialized bytes ([#12087](https://github.com/swc-project/swc/issues/12087)) ([68f0983](https://github.com/swc-project/swc/commit/68f0983877976a379cb0249c7af21898505313be))


- **(plugin)** Make raw byte reconstruction unsafe ([#12089](https://github.com/swc-project/swc/issues/12089)) ([83ab4ed](https://github.com/swc-project/swc/commit/83ab4ed6fd19782342f221bfaf05177508b73217))


- **(plugin/runner)** Write Wasmer cache atomically ([#12100](https://github.com/swc-project/swc/issues/12100)) ([3c4f404](https://github.com/swc-project/swc/commit/3c4f404bb3f54fd8a25eb9399b84a86bb3fc26fe))


- **(react-compiler)** Make fast check conservative ([#12105](https://github.com/swc-project/swc/issues/12105)) ([7e14950](https://github.com/swc-project/swc/commit/7e149500d84ae4ea3f4f43aa1b29e97b891739ad))

### Miscellaneous Tasks



- **(deps)** Update browserslist-rs to 0.20 ([#12098](https://github.com/swc-project/swc/issues/12098)) ([b395eab](https://github.com/swc-project/swc/commit/b395eabee58ec2735c09e4f29267f55cdbdde18c))

## [swc_core@v75.0.0] - 2026-07-29

### Bug Fixes



- **(es)** Preserve numeric property key identity ([#12050](https://github.com/swc-project/swc/issues/12050)) ([46900a3](https://github.com/swc-project/swc/commit/46900a31a92bdb89de94bf9264606342ec201fd3))


- **(es/ast)** Support hashing non-finite numbers ([#12043](https://github.com/swc-project/swc/issues/12043)) ([f4b85a6](https://github.com/swc-project/swc/commit/f4b85a63e9546245782068f5a9b2b7a0991cb99c))


- **(es/codegen)** Emit non-finite numeric literals ([#12047](https://github.com/swc-project/swc/issues/12047)) ([883abc4](https://github.com/swc-project/swc/commit/883abc4b97bf73a71cf1f6717238d24603ea9eb8))


- **(es/decorators)** Avoid class state leakage for nested undecorated classes ([#12076](https://github.com/swc-project/swc/issues/12076)) ([4c9d277](https://github.com/swc-project/swc/commit/4c9d27752e9889b989cff9f6b72118e240048a23))


- **(es/minifier)** Apply ToInt32 when folding bitwise NOT ([#12058](https://github.com/swc-project/swc/issues/12058)) ([550e2f7](https://github.com/swc-project/swc/commit/550e2f7881cdf2c3369a649afebd1b016485da81))


- **(es/minifier)** Avoid inexact number radix folding ([#12057](https://github.com/swc-project/swc/issues/12057)) ([506a0ea](https://github.com/swc-project/swc/commit/506a0ea89b929733fa2530181542942157ee24fb))


- **(es/minifier)** Preserve invalid Array lengths ([#12056](https://github.com/swc-project/swc/issues/12056)) ([3ce9e16](https://github.com/swc-project/swc/commit/3ce9e1693ec9586ab04b4ef9776be1233708e923))


- **(es/minifier)** Preserve non-canonical arguments access ([#12052](https://github.com/swc-project/swc/issues/12052)) ([850230b](https://github.com/swc-project/swc/commit/850230b22b6a10c025a47efaaadb6b81b5fce5e7))


- **(es/minifier)** Apply ToUint16 in fromCharCode ([#12055](https://github.com/swc-project/swc/issues/12055)) ([9ae7b92](https://github.com/swc-project/swc/commit/9ae7b9239fefc9eb781093eed5cd409bc31f34ad))


- **(es/minifier)** Index strings by UTF-16 code unit ([#12054](https://github.com/swc-project/swc/issues/12054)) ([bc263d2](https://github.com/swc-project/swc/commit/bc263d24d5f3630188751c85757f5f7e31f9fbc2))


- **(es/minifier)** Use numeric literals for non-finite values ([#12048](https://github.com/swc-project/swc/issues/12048)) ([b830786](https://github.com/swc-project/swc/commit/b83078644a7f0f1bbb56d6b45754ca9ed1bafc4b))


- **(es/minifier)** Preserve top-level declarations referenced only by direct eval ([#12029](https://github.com/swc-project/swc/issues/12029)) ([ad0e3b4](https://github.com/swc-project/swc/commit/ad0e3b49bca3a61bc8f5ac90e15dc263b9cc674c))


- **(es/optimization)** Preserve JSON numeric values ([#12051](https://github.com/swc-project/swc/issues/12051)) ([667af8c](https://github.com/swc-project/swc/commit/667af8cacdbc58e1af3887d381184355b84d4952))


- **(es/transforms)** Use numeric literals for non-finite enum values ([#12049](https://github.com/swc-project/swc/issues/12049)) ([1e3ed5c](https://github.com/swc-project/swc/commit/1e3ed5caf878cfb867a374e768ae8e8344531441))


- **(es/typescript)** Evaluate cooked enum templates ([#12059](https://github.com/swc-project/swc/issues/12059)) ([49d0b0f](https://github.com/swc-project/swc/commit/49d0b0f1ac744b04bb657a7e3147ed44ba7ecdde))


- **(html/minifier)** Preserve JSON script boundaries ([#12080](https://github.com/swc-project/swc/issues/12080)) ([e1877b4](https://github.com/swc-project/swc/commit/e1877b44bdac8abc9fd51e984d584f40f6999832))


- **(testing)** Check ignored fixtures relative to crate root ([#12073](https://github.com/swc-project/swc/issues/12073)) ([da858b4](https://github.com/swc-project/swc/commit/da858b45923c73238dc16a8a8e7ebf9e77048e71))


- **(ts/fast-strip)** Preserve UTF-16 source positions ([#12067](https://github.com/swc-project/swc/issues/12067)) ([ac4bfc9](https://github.com/swc-project/swc/commit/ac4bfc95973e50997ba1a7131ccd4d9fe1ff8898))

### Features



- **(es/minifier)** Expand support for trivial spreads ([#12068](https://github.com/swc-project/swc/issues/12068)) ([aa49e36](https://github.com/swc-project/swc/commit/aa49e36b247ce11144e03b63e52a1f7792065db1))


- **(es/react-compiler)** Expose `reactCompiler.environment.enableFunctionOutlining` ([#12030](https://github.com/swc-project/swc/issues/12030)) ([52b78aa](https://github.com/swc-project/swc/commit/52b78aa1d75b20f6bb1cddef96c9d79ab1ca5e53))

### Performance



- **(es/renamer)** Skip identity rename mappings on apply ([#12041](https://github.com/swc-project/swc/issues/12041)) ([0f9ff15](https://github.com/swc-project/swc/commit/0f9ff15f8172c4cddba8037fb9410c359830319e))

## [swc_core@v74.0.2] - 2026-07-20

### Bug Fixes



- **(ts/fast-strip)** Preserve ASI before interpolated templates ([#12040](https://github.com/swc-project/swc/issues/12040)) ([54467fe](https://github.com/swc-project/swc/commit/54467fe851eb51c751916225b5372cdd2ccae900))

### Ci



- Update rust-toolchain action pin ([#12036](https://github.com/swc-project/swc/issues/12036)) ([d1a1e23](https://github.com/swc-project/swc/commit/d1a1e23756a156e5c99113dc528d3c09684c39cd))


- Use Node.js 24 for wasm publishing ([#12038](https://github.com/swc-project/swc/issues/12038)) ([516bf3c](https://github.com/swc-project/swc/commit/516bf3c7a2a0366c1f378a515053ee7df6918f8c))

## [swc_core@v74.0.1] - 2026-07-19

### Bug Fixes



- **(es/fixer)** Preserve parens around PURE-annotated receivers ([#12022](https://github.com/swc-project/swc/issues/12022)) ([73d8941](https://github.com/swc-project/swc/commit/73d894103b4b9302ebb8a8c71a6ec19cab375d89))


- **(ts/fast-strip)** Handle generic arrow line breaks ([#12034](https://github.com/swc-project/swc/issues/12034)) ([3d82701](https://github.com/swc-project/swc/commit/3d8270109a97d991a07b6642fe595c7b576ecbc9))

### Features



- **(es/minifier)** Remove unused param for new expr ([#12027](https://github.com/swc-project/swc/issues/12027)) ([661067c](https://github.com/swc-project/swc/commit/661067cfe92d5108f9ee5f32a24f3cbf30fc6c56))

### Ci



- Use Node.js 24 by default ([#12035](https://github.com/swc-project/swc/issues/12035)) ([d658d08](https://github.com/swc-project/swc/commit/d658d08d4674961f69c3270d22722f416c1d5008))

## [swc_core@v74.0.0] - 2026-07-18

### Bug Fixes



- **(deps)** Update crossbeam-epoch to 0.9.20 ([#12004](https://github.com/swc-project/swc/issues/12004)) ([fababa1](https://github.com/swc-project/swc/commit/fababa16c16c55619164a4d9818d161072ce145f))


- **(es/hygiene)** Ignore eval in default hygiene pass ([#12003](https://github.com/swc-project/swc/issues/12003)) ([dd43ad6](https://github.com/swc-project/swc/commit/dd43ad61e802a2b7bff30896d4869f7ace49a129))


- **(es/minifier)** Measure number length precisely ([#12026](https://github.com/swc-project/swc/issues/12026)) ([54d139a](https://github.com/swc-project/swc/commit/54d139a23a8e541859a0107b269db96ba730c7a5))


- **(es/module)** Rewrite SystemJS transform ([#11996](https://github.com/swc-project/swc/issues/11996)) ([2f47530](https://github.com/swc-project/swc/commit/2f475305944477f19484117226ce4d9c864fbf5e))


- **(react-compiler)** Remove React-like prefilter ([#12007](https://github.com/swc-project/swc/issues/12007)) ([ab66869](https://github.com/swc-project/swc/commit/ab6686969decd940808bdeaea55e83953d4c6610))

### Features



- **(es/minifier)** Remove unused param for new Function or Class Expr ([#12017](https://github.com/swc-project/swc/issues/12017)) ([be56e09](https://github.com/swc-project/swc/commit/be56e09901846d01126ab6150e15aec574bc03f0))


- **(wasm)** Add @swc/nodejs-support-wasm ([#11975](https://github.com/swc-project/swc/issues/11975)) ([b617562](https://github.com/swc-project/swc/commit/b617562734d0819946ebba8d95ccdec8fe8de3b0))

### Refactor



- **(es/helpers)** Generate inline helpers from canonical ESM sources ([#12006](https://github.com/swc-project/swc/issues/12006)) ([f36e4b6](https://github.com/swc-project/swc/commit/f36e4b6d66caaad66d9e99659c0d7b5ec613e74a))


- **(es/helpers)** Remove unused jsx helper ([#12009](https://github.com/swc-project/swc/issues/12009)) ([ccbc906](https://github.com/swc-project/swc/commit/ccbc906f31f36c56bee8e4ff0ac896c656598065))


- **(es/lexer)** Remove smartstring dependency ([#12013](https://github.com/swc-project/swc/issues/12013)) ([d6833cc](https://github.com/swc-project/swc/commit/d6833cc8d7fb2714411e1795e525c4e0a3cc8225))


- **(es/minifier)** Remove ProgramData.top ([#12031](https://github.com/swc-project/swc/issues/12031)) ([a72571f](https://github.com/swc-project/swc/commit/a72571f7ed086f39cb174329dec1eabb0152e36f))


- **(es/module)** Introduce source module lowering pipeline ([#11999](https://github.com/swc-project/swc/issues/11999)) ([9609b7f](https://github.com/swc-project/swc/commit/9609b7fd1d6a28fc359615f9e6e876f82923c898))


- Remove direct rkyv dependencies ([#12010](https://github.com/swc-project/swc/issues/12010)) ([5761a2b](https://github.com/swc-project/swc/commit/5761a2b162c9ae41bd436932619d773ceb042d41))

### Ci



- Update rust-toolchain action pin ([#12021](https://github.com/swc-project/swc/issues/12021)) ([78b41b5](https://github.com/swc-project/swc/commit/78b41b59c89c50fca16edaf80d1400beb7c1a801))

## [swc_core@v73.0.0] - 2026-07-08

### Bug Fixes



- **(es/minifier)** Make Infect Collect collect every used ident ([#11998](https://github.com/swc-project/swc/issues/11998)) ([fb9ebee](https://github.com/swc-project/swc/commit/fb9ebeebc33bed96a53e44b7a84035f93d9d1ab9))


- **(es/module)** Rewrite `.tsx` imports to `.js` unless JSX is preserved ([#11995](https://github.com/swc-project/swc/issues/11995)) ([c341d9c](https://github.com/swc-project/swc/commit/c341d9c6e13bd4f71f8c5aeffc4d84ac4f82c28f))

### Refactor



- **(es/module)** Align module transform records with spec terms ([#11992](https://github.com/swc-project/swc/issues/11992)) ([f680df5](https://github.com/swc-project/swc/commit/f680df59d482de708669eb8d720dac97bd412cf3))

## [swc_core@v72.0.0] - 2026-07-06

### Bug Fixes



- **(es/minifier)** Invoke IIFE when has eval ([#11987](https://github.com/swc-project/swc/issues/11987)) ([457df11](https://github.com/swc-project/swc/commit/457df113722f972cd26e42c84fa94ff22290c94f))


- **(es/react)** Emit jsxdev source for fragments ([#11993](https://github.com/swc-project/swc/issues/11993)) ([a70ce24](https://github.com/swc-project/swc/commit/a70ce24ac453e299fb05d87f5f9e2c05b14a580b))


- **(es/react-compiler)** Correct catch and parameter scope resolution ([#11985](https://github.com/swc-project/swc/issues/11985)) ([3867e57](https://github.com/swc-project/swc/commit/3867e57e8ed55b41f63bbe9c9827a0a12bfdc2a1))

### Features



- **(bindings)** Add `lint` / `lintSync` API to `@swc/react-compiler` ([#11965](https://github.com/swc-project/swc/issues/11965)) ([ab4ce67](https://github.com/swc-project/swc/commit/ab4ce67b6339584531801583030b8f4fc3874c6e))

## [swc_core@v71.0.7] - 2026-07-04

### Bug Fixes



- **(es/minifier)** Disable IIFE invoke when there's eval ([#11984](https://github.com/swc-project/swc/issues/11984)) ([eabe4be](https://github.com/swc-project/swc/commit/eabe4be047916d437365aad256ec0932c0f50c16))

## [swc_core@v71.0.6] - 2026-07-01

### Build



- Remove vergen dependency ([#11976](https://github.com/swc-project/swc/issues/11976)) ([26d8a28](https://github.com/swc-project/swc/commit/26d8a28bd14e46b2eed6459de0309aa07a12bd86))

## [swc_core@v71.0.5] - 2026-06-29

### Bug Fixes



- **(es/fixer)** Normalize for-head ident patterns ([#11968](https://github.com/swc-project/swc/issues/11968)) ([af681bc](https://github.com/swc-project/swc/commit/af681bc4471139c60bb5e0f2df2069b9d8be7aca))


- **(es/minifier)** Preserve switch fallthrough termination ([#11971](https://github.com/swc-project/swc/issues/11971)) ([a5d19ae](https://github.com/swc-project/swc/commit/a5d19ae89ea8cc1aa80df39fe46e207130e12934))


- **(es/minifier)** Check last case ([#11972](https://github.com/swc-project/swc/issues/11972)) ([060c7ac](https://github.com/swc-project/swc/commit/060c7ac2e6795ed4c28562417167cecac3d0c5d1))


- **(es/modules)** Resolve relative symlinked inputs from cwd ([#11883](https://github.com/swc-project/swc/issues/11883)) ([01e857d](https://github.com/swc-project/swc/commit/01e857d7e2848181df9f75bf3fd968a2d44309ad))

### Testing



- **(react-compiler)** Add build-pass fixtures for wrapped assignment targets ([#11967](https://github.com/swc-project/swc/issues/11967)) ([58d9b53](https://github.com/swc-project/swc/commit/58d9b537b04c2c0e158280b9b2cef463415ca6a2))

## [swc_core@v71.0.4] - 2026-06-26

### Bug Fixes



- **(es/minifier)** Eliminate unused classes with cyclic references ([#11963](https://github.com/swc-project/swc/issues/11963)) ([63a94b9](https://github.com/swc-project/swc/commit/63a94b92c2ef96d64413f0e29af7dbc3594ead5a))

### Documentation



- **(agents)** Document minifier assumptions ([#11966](https://github.com/swc-project/swc/issues/11966)) ([58df612](https://github.com/swc-project/swc/commit/58df612bf65b2e89f85120fad0c537f3bb3834a8))

### Ci



- Allow publish milestone PR updates ([#11960](https://github.com/swc-project/swc/issues/11960)) ([885d3e2](https://github.com/swc-project/swc/commit/885d3e22796b6c1f6512d827fdb77c31a9df706e))


- Allow memmap2 advisory ([#11961](https://github.com/swc-project/swc/issues/11961)) ([0be5872](https://github.com/swc-project/swc/commit/0be5872e6af5539f3ced5aa1c4ffbe3bffd505f8))

## [swc_core@v71.0.3] - 2026-06-22

### Bug Fixes



- **(react-compiler)** Disable parser default features ([#11957](https://github.com/swc-project/swc/issues/11957)) ([75ddb28](https://github.com/swc-project/swc/commit/75ddb28bceb2c88ea5f0aaa21e19d4f83f4ae5c7))

## [swc_core@v71.0.2] - 2026-06-22

### Bug Fixes



- **(es/parser)** Allow no-default builds ([#11956](https://github.com/swc-project/swc/issues/11956)) ([baab240](https://github.com/swc-project/swc/commit/baab240500b8d7329fabfb3ec936ba62b59742db))

## [swc_core@v71.0.1] - 2026-06-21

### Bug Fixes



- **(react-compiler)** React compiler AST conversion for wrapped assignment targets ([#11952](https://github.com/swc-project/swc/issues/11952)) ([fc9b453](https://github.com/swc-project/swc/commit/fc9b4537a0e4adf8bce0f8834b7805a75a448a5b))

## [swc_core@v71.0.0] - 2026-06-21

### Bug Fixes



- **(es/es2022)** Correct scope for private property brand checks ([#11953](https://github.com/swc-project/swc/issues/11953)) ([fb5afa2](https://github.com/swc-project/swc/commit/fb5afa22796439b41a0b261b6a4823cab0dcc8df))


- **(es/minifier)** Gate Number(x) -> +x on unsafe flag ([#11944](https://github.com/swc-project/swc/issues/11944)) ([#11949](https://github.com/swc-project/swc/issues/11949)) ([6176019](https://github.com/swc-project/swc/commit/617601978a4090cde8c0dd900c079cc7eb64b642))


- **(react-compiler)** Avoid reporting non-fatal success errors as diagnostics ([#11951](https://github.com/swc-project/swc/issues/11951)) ([cb4cb23](https://github.com/swc-project/swc/commit/cb4cb230ec473cb42ccd27dc8d20702ccb24e653))

### Miscellaneous Tasks



- **(es/react-compiler)** Update forked react compiler to 0.2.0 ([#11946](https://github.com/swc-project/swc/issues/11946)) ([6fbe188](https://github.com/swc-project/swc/commit/6fbe188741cebee363e7afeec4b0c4aa96144070))

### Refactor



- **(es/react-compiler)** Preserve TS metadata during AST roundtrip ([#11950](https://github.com/swc-project/swc/issues/11950)) ([9c4dec3](https://github.com/swc-project/swc/commit/9c4dec3799bc65782823281ba9b2bb714c43181c))

## [swc_core@v70.0.0] - 2026-06-18

### Bug Fixes



- **(es/react-compiler)** Scope ClassStaticBlock and TsModuleBlock as var boundaries ([#11943](https://github.com/swc-project/swc/issues/11943)) ([1ee74a0](https://github.com/swc-project/swc/commit/1ee74a0cc5938a720e106221374c0d894396a16d))

### Refactor



- Remove production tracing hooks ([#11945](https://github.com/swc-project/swc/issues/11945)) ([0dffdc4](https://github.com/swc-project/swc/commit/0dffdc4998a5b8605de8f07fb0518bc60495a931))

## [swc_core@v69.0.0] - 2026-06-16

### Features



- **(swc)** Gate react compiler re-export ([#11941](https://github.com/swc-project/swc/issues/11941)) ([dcc0f2d](https://github.com/swc-project/swc/commit/dcc0f2d0c5c5b68656065277b0b84572286693a5))

## [swc_core@v68.1.2] - 2026-06-16

### Bug Fixes



- **(es/react-compiler)** Skip TypeScript `this` pseudo-params in scope collector ([#11940](https://github.com/swc-project/swc/issues/11940)) ([9066c43](https://github.com/swc-project/swc/commit/9066c4319a8c4e8bf9dc97885d2d7ff3a26cf79f))

## [swc_core@v68.1.1] - 2026-06-15

### Bug Fixes



- **(es/minifier)** Preserve `cooked` when concatenating template literals ([#11939](https://github.com/swc-project/swc/issues/11939)) ([a7244a6](https://github.com/swc-project/swc/commit/a7244a65e2dcb28f20ab6d747fd782d02a8eebf9))

## [swc_core@v68.1.0] - 2026-06-15

### Bug Fixes



- **(es/parser)** Parse Flow bare renders types ([#11929](https://github.com/swc-project/swc/issues/11929)) ([a71c8eb](https://github.com/swc-project/swc/commit/a71c8eba7b0ef4280b8866cd8e6eebc5be10f0dc))

### Documentation



- Document untrusted input security scope ([#11937](https://github.com/swc-project/swc/issues/11937)) ([677305b](https://github.com/swc-project/swc/commit/677305b6fb204d5ffd391616f3e091c5c190893a))

### Features



- **(es/react-compiler)** Add React Compiler ([#11917](https://github.com/swc-project/swc/issues/11917)) ([b182fbd](https://github.com/swc-project/swc/commit/b182fbd5bc0336f33ac1dec4ca0027d5b25ce1e3))

## [swc_core@v68.0.6] - 2026-06-09

### Bug Fixes



- **(bindings/node)** Preserve source context for AST transforms ([#11920](https://github.com/swc-project/swc/issues/11920)) ([b6dfa74](https://github.com/swc-project/swc/commit/b6dfa74d9e518904f93a39ad05ab2e17e3229d2d))


- **(es/codegen)** Emit `export as namespace` correctly ([#11923](https://github.com/swc-project/swc/issues/11923)) ([4e1f832](https://github.com/swc-project/swc/commit/4e1f8326295932d77faa3d617a5b7cb8ba993a38))


- **(es/codegen)** Emit `export as namespace` minified correctly ([#11924](https://github.com/swc-project/swc/issues/11924)) ([7157499](https://github.com/swc-project/swc/commit/71574992dde5c4ef5de6a564ea096d48d739b6e2))


- **(es/fixer)** Preserve new tagged template callee parens ([#11922](https://github.com/swc-project/swc/issues/11922)) ([242a03a](https://github.com/swc-project/swc/commit/242a03a5fcd6542eab527dfdcb67590b0b477eba))


- **(es/minifier)** Handle unknown member props ([#11927](https://github.com/swc-project/swc/issues/11927)) ([e59ba68](https://github.com/swc-project/swc/commit/e59ba6890764a2f121c38df1a71d5f70e179b08d))


- **(es/parser)** Handle Flow async generic arrows ([#11926](https://github.com/swc-project/swc/issues/11926)) ([b9b8993](https://github.com/swc-project/swc/commit/b9b8993391168e6b83e9f84b3c4c063cf4ccd4f7))

## [swc_core@v68.0.5] - 2026-06-04

### Bug Fixes



- **(swc_common)** Fix sourcemap panic for multibyte mapping positions ([#11918](https://github.com/swc-project/swc/issues/11918)) ([40c1601](https://github.com/swc-project/swc/commit/40c16011bc5487732483164886d8031f3f03cf79))

### Revert



- **(swc_common)** Revert sourcemap multibyte mapping clamp ([#11919](https://github.com/swc-project/swc/issues/11919)) ([08b4200](https://github.com/swc-project/swc/commit/08b420000bce30b0d96d480201c852b2639fc680))

## [swc_core@v68.0.4] - 2026-06-02

### Bug Fixes



- **(es/decorators)** Handle import types in decorator metadata ([#11916](https://github.com/swc-project/swc/issues/11916)) ([f411429](https://github.com/swc-project/swc/commit/f4114297983e1f62220f57caaa4e2138ab906f5d))

## [swc_core@v68.0.3] - 2026-06-01

### Bug Fixes



- **(es/renamer)** Avoid duplicate mangled names across eval scope boundaries ([#11913](https://github.com/swc-project/swc/issues/11913)) ([4a1af84](https://github.com/swc-project/swc/commit/4a1af846d2cc0039b3a0d6e997f8c1c131e22a2b))

### Documentation



- Fix architecture fixer link ([#11911](https://github.com/swc-project/swc/issues/11911)) ([51cbc8c](https://github.com/swc-project/swc/commit/51cbc8c8d24021c59895c7787aa800d4a5fb4110))

## [swc_core@v68.0.2] - 2026-05-29

### Bug Fixes



- **(es/compat)** Rewrite this in destructuring defaults ([#11909](https://github.com/swc-project/swc/issues/11909)) ([68af779](https://github.com/swc-project/swc/commit/68af779eff35120407a7147b3b60700c54db243c))

## [swc_core@v68.0.0] - 2026-05-28

### Bug Fixes



- **(plugin)** Avoid importing __free from env ([#11908](https://github.com/swc-project/swc/issues/11908)) ([4584296](https://github.com/swc-project/swc/commit/4584296629bd87f7186a09b0ec37d5ab3dd3ff94))

## [swc_core@v67.0.4] - 2026-05-28

### Bug Fixes



- **(swc)** Preserve plugin error context ([#11904](https://github.com/swc-project/swc/issues/11904)) ([4e2e9fc](https://github.com/swc-project/swc/commit/4e2e9fc3900475085e3f426e59e81d3a51fa34fa))

## [swc_core@v67.0.3] - 2026-05-27

### Performance



- Optimize Atom equality ([#11902](https://github.com/swc-project/swc/issues/11902)) ([c6f8cb0](https://github.com/swc-project/swc/commit/c6f8cb087678bcaeb4ab7802a6f6805ef6ddd82c))

## [swc_core@v67.0.2] - 2026-05-27

### Revert



- **(es/decorators)** Revert decorator initializer ordering ([#11901](https://github.com/swc-project/swc/issues/11901)) ([a3f23b1](https://github.com/swc-project/swc/commit/a3f23b10986654bcc7296283786d90934a39a53b))

## [swc_core@v67.0.0] - 2026-05-25

### Bug Fixes



- **(es/decorators)** Delay 2022 decorator initializers after private fields ([#11847](https://github.com/swc-project/swc/issues/11847)) ([3f1a4f5](https://github.com/swc-project/swc/commit/3f1a4f59670f58533d6f7545b671704d0ef469de))

### Performance



- Lazily compute source file hashes ([#11879](https://github.com/swc-project/swc/issues/11879)) ([a3cfbd7](https://github.com/swc-project/swc/commit/a3cfbd7be01b11aada1f31f4217c7bcde7666bd2))

### Ci



- Pass publish docker env explicitly ([#11888](https://github.com/swc-project/swc/issues/11888)) ([c5f7547](https://github.com/swc-project/swc/commit/c5f7547cf68a4803aec3e88901e0d6b57ebbeb55))


- Lock issues closed by merged prs ([#11887](https://github.com/swc-project/swc/issues/11887)) ([6bd74e5](https://github.com/swc-project/swc/commit/6bd74e5683ed43640db64f78dc74001a056c1bfa))


- Provide aarch64 musl linker in publish job ([#11889](https://github.com/swc-project/swc/issues/11889)) ([20234fd](https://github.com/swc-project/swc/commit/20234fd265f8f86f0c81c31c36e467d405a04d01))


- Fix publish musl linker and windows tests ([#11890](https://github.com/swc-project/swc/issues/11890)) ([a798a23](https://github.com/swc-project/swc/commit/a798a23e5f5018e5c01f874457aa20370c0d7058))


- Make minifier test path explicit ([#11891](https://github.com/swc-project/swc/issues/11891)) ([e7cba97](https://github.com/swc-project/swc/commit/e7cba972ff25565208c4448accab19c259e6947c))

## [swc_core@v66.0.5] - 2026-05-22

### Bug Fixes



- **(es/minifier)** Preserve default parameter object props ([#11884](https://github.com/swc-project/swc/issues/11884)) ([71ff84f](https://github.com/swc-project/swc/commit/71ff84f19762306ab9b86accb29eb6ed83c46f84))

### Documentation



- Clarify untrusted input security model ([#11882](https://github.com/swc-project/swc/issues/11882)) ([5463777](https://github.com/swc-project/swc/commit/546377770e164aead174404fb678319c9c56a9dc))

### Ci



- Update corepack in publish docker jobs ([#11885](https://github.com/swc-project/swc/issues/11885)) ([9a7d954](https://github.com/swc-project/swc/commit/9a7d954c4939b12da4c60023eba50d6df8086fd7))

## [swc_core@v66.0.4] - 2026-05-22

### Bug Fixes



- **(es/minifier)** Respect ecma for iife temp vars ([#11873](https://github.com/swc-project/swc/issues/11873)) ([e481934](https://github.com/swc-project/swc/commit/e481934a63c0ee891e4a770c4f0cd5ec3fd8624e))


- **(es/parser)** Reject object-rest assignment to array/object literal ([#11875](https://github.com/swc-project/swc/issues/11875)) ([7b57d1f](https://github.com/swc-project/swc/commit/7b57d1f8717d8bf6be0b617b04bc6e219a2b3775))


- **(es/parser)** Reject object rest assignment to literals ([#11881](https://github.com/swc-project/swc/issues/11881)) ([4ec2eaf](https://github.com/swc-project/swc/commit/4ec2eaf4d89ddd95293b8f09169a88b0434c5a13))


- **(ts/fast-strip)** Reject unsafe assertion erasure in binary expressions ([#11828](https://github.com/swc-project/swc/issues/11828)) ([aa5b539](https://github.com/swc-project/swc/commit/aa5b539b277dbf4c68c87380d16f4b8713145df3))

### Documentation



- Add security policy ([#11876](https://github.com/swc-project/swc/issues/11876)) ([6c43c2d](https://github.com/swc-project/swc/commit/6c43c2de9cb9d5516b0ac87101345940964e943e))


- Clarify security scope for npm packages ([#11877](https://github.com/swc-project/swc/issues/11877)) ([4662db8](https://github.com/swc-project/swc/commit/4662db8fe3e503f298a285697ea63ecc1ca3b958))

### Performance



- **(es/codegen)** Remove JsWriter last_srcmap cache ([#11869](https://github.com/swc-project/swc/issues/11869)) ([3bc1c2b](https://github.com/swc-project/swc/commit/3bc1c2b9b2594b05478dc4240977b981d6f8521b))

## [swc_core@v66.0.3] - 2026-05-19

### Miscellaneous Tasks



- **(es/minifier)** Fix typo in debug log ([#11866](https://github.com/swc-project/swc/issues/11866)) ([3de0254](https://github.com/swc-project/swc/commit/3de0254db7fae5a2883af78b8b7d57af4cb94531))

### Performance



- **(es/codegen)** Speed up JsWriter position and srcmap tracking ([#11867](https://github.com/swc-project/swc/issues/11867)) ([dbceade](https://github.com/swc-project/swc/commit/dbceade22809ac9a9cb7548456ab335df26fb046))

## [swc_core@v66.0.2] - 2026-05-17

### Bug Fixes



- **(typescript)** Strip parameter binding defaults in dts ([#11857](https://github.com/swc-project/swc/issues/11857)) ([800bc17](https://github.com/swc-project/swc/commit/800bc170334a74191eb5ae21e3bfc96bf6f7fe56))

### Miscellaneous Tasks



- **(html)** Add webcontainer fallback for `@swc/html` ([#11860](https://github.com/swc-project/swc/issues/11860)) ([7692eed](https://github.com/swc-project/swc/commit/7692eed981916bb01a3c4c231b3af012d4993d9e))

## [swc_core@v66.0.1] - 2026-05-15

### Bug Fixes



- **(ts/fast-dts)** Strip definite assertions in dts ([#11858](https://github.com/swc-project/swc/issues/11858)) ([2ab1b8a](https://github.com/swc-project/swc/commit/2ab1b8a50f2af3d8b4c42d6c4dd4f2051940cae0))

## [swc_core@v66.0.0] - 2026-05-15

### Performance



- **(ecma)** Reduce transformer compat overhead ([#11856](https://github.com/swc-project/swc/issues/11856)) ([d03cb71](https://github.com/swc-project/swc/commit/d03cb71fb8b39f01f0ad704473109294e52e07fd))

### Security



- Update rkyv and Rust dependencies ([#11851](https://github.com/swc-project/swc/issues/11851)) ([20d92eb](https://github.com/swc-project/swc/commit/20d92eb3c8dee378f046a6bff839913600a1fbdb))


- Harden PR workflow permissions ([#11849](https://github.com/swc-project/swc/issues/11849)) ([e199564](https://github.com/swc-project/swc/commit/e199564ebaae88ec121a777cf0ec4eec9644aed5))

## [swc_core@v65.1.0] - 2026-05-14

### Performance



- **(es/minifier)** Reduce minifier profiling hotspots ([#11853](https://github.com/swc-project/swc/issues/11853)) ([28c1091](https://github.com/swc-project/swc/commit/28c1091adb2c6f6d0e46daa5595908d1ba6fccb7))


- Optimize es parser comment finalization ([#11852](https://github.com/swc-project/swc/issues/11852)) ([2959ddf](https://github.com/swc-project/swc/commit/2959ddf87af0ac95eb5176180782819bd1073d66))

### Security



- Save CI caches only on main ([#11848](https://github.com/swc-project/swc/issues/11848)) ([7582529](https://github.com/swc-project/swc/commit/75825293150b548216bf5c08531e1850bd064fcb))

## [swc_core@v65.0.4] - 2026-05-11

### Bug Fixes



- **(es/minifier)** Avoid generating mangled property names that collide with existing properties ([#11839](https://github.com/swc-project/swc/issues/11839)) ([9b4fab5](https://github.com/swc-project/swc/commit/9b4fab58c90256a6da688de87ea405225a5a6fdb))

### Features



- **(es/minifier)** Fine grained effect analysis of class ([#11814](https://github.com/swc-project/swc/issues/11814)) ([c9058ad](https://github.com/swc-project/swc/commit/c9058adb5bb7d6bbe354e6136685271f722354a0))


- **(swc_cli)** Implement all features for `swc_cli` ([#11797](https://github.com/swc-project/swc/issues/11797)) ([9300ede](https://github.com/swc-project/swc/commit/9300ede1d495463042da1db11754c76057a50954))

## [swc_core@v65.0.3] - 2026-05-04

### Bug Fixes



- **(es/minifier)** Preserve args for destructured callbacks ([#11830](https://github.com/swc-project/swc/issues/11830)) ([21873b0](https://github.com/swc-project/swc/commit/21873b06df3fd62d952a21cf879e14d11d4b39d7))


- **(es/react)** Exclude self-recursive hooks from refresh dependency array ([#11838](https://github.com/swc-project/swc/issues/11838)) ([9101c71](https://github.com/swc-project/swc/commit/9101c719fa8f3f5cb410d716d4f50544650cd81e))

### Documentation



- Update agent guidance ([#11842](https://github.com/swc-project/swc/issues/11842)) ([bf2d015](https://github.com/swc-project/swc/commit/bf2d0154cf8b66fdab16085585fda0086d297a64))

### Testing



- **(es/minifier)** Move issue_11835 fixture out of terser folder ([#11840](https://github.com/swc-project/swc/issues/11840)) ([3dd3431](https://github.com/swc-project/swc/commit/3dd34310d429baff6e8d1a6393266c648684d3c6))

## [swc_core@v65.0.2] - 2026-05-02

### Bug Fixes



- **(es/minifier)** Preserve for-init sequence order ([#11837](https://github.com/swc-project/swc/issues/11837)) ([16a56d0](https://github.com/swc-project/swc/commit/16a56d031fd801796df6b648bc533b97e27b39f8))


- **(es/parser)** Parse empty Flow exact object type ([#11836](https://github.com/swc-project/swc/issues/11836)) ([3d18a26](https://github.com/swc-project/swc/commit/3d18a2673a69e6e6172c161815fd576c41d59330))

### Features



- Move swc ast explorer into workspace ([#11831](https://github.com/swc-project/swc/issues/11831)) ([02a8f81](https://github.com/swc-project/swc/commit/02a8f8123bdec3e8291a2f82ccf01d3e44114c49))

## [swc_core@v65.0.1] - 2026-04-27

### Bug Fixes



- **(ci)** Update rand lockfile entries ([#11827](https://github.com/swc-project/swc/issues/11827)) ([7988966](https://github.com/swc-project/swc/commit/7988966eb33d2404fe588ec50345100ea57a3cf4))


- **(es/minifier)** Fold unary bool nullish coalescing ([#11826](https://github.com/swc-project/swc/issues/11826)) ([e39ae3d](https://github.com/swc-project/swc/commit/e39ae3d3489373414ef23177b82f0ab77250a1f2))

## [swc_core@v65.0.0] - 2026-04-27

### Bug Fixes



- **(deploy)** Fix musl binding test workflow ([#11804](https://github.com/swc-project/swc/issues/11804)) ([c30a522](https://github.com/swc-project/swc/commit/c30a5226920311a26f2b9692d057a50b18266d30))


- **(deploy)** Build package ts before Linux GNU binding tests ([#11806](https://github.com/swc-project/swc/issues/11806)) ([a3d3ef3](https://github.com/swc-project/swc/commit/a3d3ef3924a80e19101a9735bf357ac14cd68fbc))


- **(es/flow)** Fix Flow type-only modules in script transforms ([#11817](https://github.com/swc-project/swc/issues/11817)) ([be38316](https://github.com/swc-project/swc/commit/be38316f9a7242f2d3765503216b9c3116021b1c))


- **(es/flow)** Avoid restoring module context when flow syntax is enabled ([#11819](https://github.com/swc-project/swc/issues/11819)) ([3ed7243](https://github.com/swc-project/swc/commit/3ed724389a55847f5e236421c23f2cd85a7208b3))


- **(es/minifier)** Preserve frozen spread registry keys ([#11825](https://github.com/swc-project/swc/issues/11825)) ([347181c](https://github.com/swc-project/swc/commit/347181c45717431a64cb60e0d6ccbe667322a809))


- **(es/parser)** Align Flow generic arrow JSX disambiguation ([#11821](https://github.com/swc-project/swc/issues/11821)) ([28a7fad](https://github.com/swc-project/swc/commit/28a7fadc2acf95500d934988617b73f0debf5a53))

### Features



- **(es)** Add `jsc.preserveSymlinks` to `swc::Options` ([#11813](https://github.com/swc-project/swc/issues/11813)) ([fe38342](https://github.com/swc-project/swc/commit/fe38342b8fa960b430300f2491a5695c09debf4c))

## [swc_core@v64.0.0] - 2026-04-17

### Bug Fixes



- **(es/jsx)** Preserve quoted JSX attribute newlines ([#11796](https://github.com/swc-project/swc/issues/11796)) ([9fe56c8](https://github.com/swc-project/swc/commit/9fe56c88553bb79254a7a5e991bfedc5f6c689e1))


- **(es/minifier)** Support full ES version parsing in minify ([#11800](https://github.com/swc-project/swc/issues/11800)) ([af1f08f](https://github.com/swc-project/swc/commit/af1f08f09e749392815f0449ffac2bdd62a5b0e3))


- **(es/module)** Add opt-in symlink-preserving resolver ([#11801](https://github.com/swc-project/swc/issues/11801)) ([6028240](https://github.com/swc-project/swc/commit/6028240017608aac8d80d2c1ff37cf9f13534af6))


- **(es/parser)** Allow return type annotation on Flow constructors ([#11790](https://github.com/swc-project/swc/issues/11790)) ([d66b29c](https://github.com/swc-project/swc/commit/d66b29c11d7e9709906e7c6ba6a98fcde428ca65))


- **(es/parser)** Support Flow anonymous keyof indexers ([#11792](https://github.com/swc-project/swc/issues/11792)) ([452c4e5](https://github.com/swc-project/swc/commit/452c4e59e6230e36ab2ef19608d214b72d3baf72))


- **(es/parser)** Add Flow strip RN and RNW regression corpus ([#11799](https://github.com/swc-project/swc/issues/11799)) ([23a9109](https://github.com/swc-project/swc/commit/23a9109396dc1fcd496e2fbf90552fce0d5ca55b))

### Documentation



- Require PR template for pull requests ([#11793](https://github.com/swc-project/swc/issues/11793)) ([3a1084a](https://github.com/swc-project/swc/commit/3a1084ad1860afdbea2703f13030c3baaaf778db))

### Features



- **(es/minify)** Support extracting comments ([#11798](https://github.com/swc-project/swc/issues/11798)) ([5986411](https://github.com/swc-project/swc/commit/5986411655d7b9e3a1d4e401de9fbda94164c0a3))

## [swc_core@v63.1.2] - 2026-04-14

### Bug Fixes



- **(es/decorators)** Preserve super in moved static members ([#11781](https://github.com/swc-project/swc/issues/11781)) ([778328e](https://github.com/swc-project/swc/commit/778328e5b40232b311e33e0dede4f1f53e523c4a))


- **(es/decorators)** Scope moved static super rewrite ([#11782](https://github.com/swc-project/swc/issues/11782)) ([f73cacc](https://github.com/swc-project/swc/commit/f73cacca16c628cf59820eddb6594fd08f124d6d))


- **(es/parser)** Parse mixed Flow anonymous callable params ([#11786](https://github.com/swc-project/swc/issues/11786)) ([05e7b69](https://github.com/swc-project/swc/commit/05e7b69373d3b1e4957f557cb3d640b59998d8a7))

### Performance



- **(swc)** Use larger input for es/full benchmarks ([#11779](https://github.com/swc-project/swc/issues/11779)) ([4409920](https://github.com/swc-project/swc/commit/44099207878c2e7f6ec75379040402057ad4f97b))

### Build



- Update `rustc` to `nightly-2026-04-10` ([#11783](https://github.com/swc-project/swc/issues/11783)) ([6facc79](https://github.com/swc-project/swc/commit/6facc79dc4022e9a31dcb1c7e8952917f88867e9))

## [swc_core@v63.1.1] - 2026-04-09

### Documentation



- Document Flow strip support ([#11778](https://github.com/swc-project/swc/issues/11778)) ([8f176cc](https://github.com/swc-project/swc/commit/8f176cc907093bc80c6792744ea215b69ff62efb))

### Features



- **(swc_common)** Add SourceMapper.map_raw_pos ([#11777](https://github.com/swc-project/swc/issues/11777)) ([7d2e94c](https://github.com/swc-project/swc/commit/7d2e94ce379ba8fc738a5697299cdb9a3c748e8a))

## [swc_core@v63.1.0] - 2026-04-08

### Bug Fixes



- **(es/typescript)** Handle TypeScript expressions in enum transformation ([#11769](https://github.com/swc-project/swc/issues/11769)) ([85aa4a8](https://github.com/swc-project/swc/commit/85aa4a8b95f08d97df47d11f5c2fd11f7db97381))

### Refactor



- **(es/minifier)** Inline into shorthand prop early ([#11766](https://github.com/swc-project/swc/issues/11766)) ([450bdfa](https://github.com/swc-project/swc/commit/450bdfa14f61ca008f5399d7292d5d9bc5e07380))

## [swc_core@v63.0.0] - 2026-04-08

### Bug Fixes



- **(es/transforms)** Rewrite class references in non-static members ([#11772](https://github.com/swc-project/swc/issues/11772)) ([fff1426](https://github.com/swc-project/swc/commit/fff1426c86cd47d0d879c5e7c4f029c4adb132e7))

### Features



- **(swc_config)** Add Hash/Eq for options and CachedRegex ([#11775](https://github.com/swc-project/swc/issues/11775)) ([86a4c38](https://github.com/swc-project/swc/commit/86a4c383b8da40a53bad1b1b5098227d3087927c))

## [swc_core@v61.0.1] - 2026-04-03

### Ci



- Add manual Publish crates workflow ([#11763](https://github.com/swc-project/swc/issues/11763)) ([169c961](https://github.com/swc-project/swc/commit/169c96107357653fa0d1c0feb715aa2312481e0a))


- Add misc npm publish workflow ([#11764](https://github.com/swc-project/swc/issues/11764)) ([236eff0](https://github.com/swc-project/swc/commit/236eff01dd30e780596ed33704b85bf91491bc10))

## [swc_core@v61.0.0] - 2026-04-02

### Bug Fixes



- **(es/minifier)** Handle `toExponential(undefined)` ([#11583](https://github.com/swc-project/swc/issues/11583)) ([cd94a31](https://github.com/swc-project/swc/commit/cd94a3141621cec617dac7e84c50070cd598ec46))


- **(es/minifier)** Cap deep if_return conditional chains ([#11758](https://github.com/swc-project/swc/issues/11758)) ([a92fa3e](https://github.com/swc-project/swc/commit/a92fa3e8e27f604186a2393284d3deb67a9146f1))


- **(es/minifier)** Inline prop shorthand in computed props ([#11760](https://github.com/swc-project/swc/issues/11760)) ([71feafb](https://github.com/swc-project/swc/commit/71feafb4bc79883a558164e9543ae4ecedc9187e))


- **(es/regexp)** Preserve source for wrapped named groups ([#11757](https://github.com/swc-project/swc/issues/11757)) ([7e56fe5](https://github.com/swc-project/swc/commit/7e56fe5cb4dfc3fc1758e2139949107d5eaa8e47))


- **(html/codegen)** Keep </p> for span-parent paragraphs ([#11756](https://github.com/swc-project/swc/issues/11756)) ([ede9950](https://github.com/swc-project/swc/commit/ede9950d35cdd4968331ac0111cdb413e60f3438))


- **(swc_common)** Make `eat_byte` unsafe to prevent UTF-8 boundary violation ([#11731](https://github.com/swc-project/swc/issues/11731)) ([669a659](https://github.com/swc-project/swc/commit/669a659c6e29c12eba793e646c6b29002782a84c))

### Refactor



- **(es/minifier)** Inline usage analyzer and remove crate ([#11750](https://github.com/swc-project/swc/issues/11750)) ([7d8d11b](https://github.com/swc-project/swc/commit/7d8d11b53ad046cafce6aff76672df41ad276615))


- **(react-compiler)** Remove compiler impl and keep fast_check ([#11753](https://github.com/swc-project/swc/issues/11753)) ([f21d336](https://github.com/swc-project/swc/commit/f21d33629033f305d300d91982d0a87bc807e427))

## [swc_core@v60.0.0] - 2026-03-30

### Bug Fixes



- **(es/decorators)** Scope 2023-11 implicit-global rewrite to decorator-lifted exprs ([#11743](https://github.com/swc-project/swc/issues/11743)) ([1c01bbb](https://github.com/swc-project/swc/commit/1c01bbb46ddb33b380b8216235c1e6f2767d0aae))


- **(es/parser)** Parse key Flow forms from #11729 (phase 1) ([#11733](https://github.com/swc-project/swc/issues/11733)) ([886fe53](https://github.com/swc-project/swc/commit/886fe533ad7edfb13804be3a779eccb160cf69e7))


- **(es/parser)** Close remaining Flow parser gaps for #11729 (phase 2) ([#11740](https://github.com/swc-project/swc/issues/11740)) ([8d36f05](https://github.com/swc-project/swc/commit/8d36f05499f7e2cc5c568227d05e5f912e01509b))

### Features



- **(es/minifier)** Remove useless arguments for non inlined callee ([#11645](https://github.com/swc-project/swc/issues/11645)) ([bab249e](https://github.com/swc-project/swc/commit/bab249ef031f71ebe4089b15a03b435d7258e895))


- **(react-compiler)** Advance SWC parity for upstream fixtures ([#11724](https://github.com/swc-project/swc/issues/11724)) ([468da70](https://github.com/swc-project/swc/commit/468da70bbdf876e44155fda09cbca7ee939fa68f))


- **(react-compiler)** Tighten core validation parity for upstream fixtures ([#11734](https://github.com/swc-project/swc/issues/11734)) ([7e2cf8d](https://github.com/swc-project/swc/commit/7e2cf8d46a6f41967b93858d9f3269ae46370d14))


- **(react-compiler)** Improve SWC parity for early-return and hooks validation ([#11738](https://github.com/swc-project/swc/issues/11738)) ([4739c58](https://github.com/swc-project/swc/commit/4739c586d0deb88d3d536835adb873b9c036bef5))


- **(react-compiler)** M1 memo validators + lint gating alignment ([#11739](https://github.com/swc-project/swc/issues/11739)) ([7e1ad26](https://github.com/swc-project/swc/commit/7e1ad26b49295085208c2e4ddfb175c479da53bc))


- **(react-compiler)** Improve Stage A diagnostic parity and validation aggregation ([#11745](https://github.com/swc-project/swc/issues/11745)) ([0e2075e](https://github.com/swc-project/swc/commit/0e2075e4addc9771dbe5388b6d30fd4344308bd1))


- **(react-compiler)** Continue swc parity for dependency handling ([#11747](https://github.com/swc-project/swc/issues/11747)) ([83688c8](https://github.com/swc-project/swc/commit/83688c8af8695b895d871a4d6d9530d89fcba2a9))

### Ci



- Install zig for core ppc64le/s390x nightly cross builds ([#11725](https://github.com/swc-project/swc/issues/11725)) ([09c4be0](https://github.com/swc-project/swc/commit/09c4be00656d2d64e80ffb0ae250c53db645a39c))

## [swc_core@v59.0.1] - 2026-03-22

### Features



- **(react-compiler)** Improve lint rename and gating parity ([#11721](https://github.com/swc-project/swc/issues/11721)) ([5f89ee7](https://github.com/swc-project/swc/commit/5f89ee70d5af99a382a8f8ca16ba913b1ddd746e))

### Testing



- Move TS decorator fixtures out of proposal crate ([#11723](https://github.com/swc-project/swc/issues/11723)) ([e29d58c](https://github.com/swc-project/swc/commit/e29d58c74b345dc783b8132bea15439f8dcd4119))

### Ci



- Bump cargo-mono to 0.5.3 ([#11722](https://github.com/swc-project/swc/issues/11722)) ([b5272af](https://github.com/swc-project/swc/commit/b5272af0f80047ffb98a1eed5de1f1d391657aa2))

## [swc_core@v59.0.0] - 2026-03-22

### Bug Fixes



- **(cli)** Honor externalHelpers=false in rust binary ([#11693](https://github.com/swc-project/swc/issues/11693)) ([1be052e](https://github.com/swc-project/swc/commit/1be052e36154ed0382aeb93a4ff8f9e441ffbdca))


- **(cli)** Skip mkdir when --out-file targets the current directory ([#11720](https://github.com/swc-project/swc/issues/11720)) ([f3f4e51](https://github.com/swc-project/swc/commit/f3f4e51cedb3051a7c75c0cdecaa17e1d276597f))


- **(es/decorators)** Resolve 2022-03 issues #9565/#9078/#9079 and add regressions ([#11698](https://github.com/swc-project/swc/issues/11698)) ([a025d2b](https://github.com/swc-project/swc/commit/a025d2bc2fa482b675084f5802865cd02c8b63c4))


- **(es/fixer)** Wrap new opt chain ([#11618](https://github.com/swc-project/swc/issues/11618)) ([fdcd184](https://github.com/swc-project/swc/commit/fdcd184a2ad3295015faf51fde62dbe4b700515e))


- **(es/flow)** Normalize module await bindings for Hermes parity ([#11703](https://github.com/swc-project/swc/issues/11703)) ([73d8761](https://github.com/swc-project/swc/commit/73d87616f5db5146fac774cd60d5ec18195140c3))


- **(es/minifier)** Fix compatibility for Wasm plugin (`swc_ast_unknown`) ([#11641](https://github.com/swc-project/swc/issues/11641)) ([abd0e45](https://github.com/swc-project/swc/commit/abd0e45fb9cee9f79fb58d3a520f9ff92ecf4566))


- **(es/module)** Avoid rewriting unknown relative extensions ([#11713](https://github.com/swc-project/swc/issues/11713)) ([ed09218](https://github.com/swc-project/swc/commit/ed092184839057467702976ad43ed4e3f902dc6b))


- **(es/regexp)** Implement transform-named-capturing-groups-regex ([#11642](https://github.com/swc-project/swc/issues/11642)) ([f62bfa9](https://github.com/swc-project/swc/commit/f62bfa90701cdcfe87af082d5104f0c1e2dd7e0d))


- **(es/types)** Add new options types ([#11683](https://github.com/swc-project/swc/issues/11683)) ([62eeee1](https://github.com/swc-project/swc/commit/62eeee15324a6aa25a2e17d497f1d41900cbac99))


- Update lz4_flex to resolve RUSTSEC-2026-0041 ([#11701](https://github.com/swc-project/swc/issues/11701)) ([7528507](https://github.com/swc-project/swc/commit/7528507bc6d3fb723742e62abb156d510fba1329))

### Documentation



- **(agents)** Improve guidance ([#11626](https://github.com/swc-project/swc/issues/11626)) ([1cdfec9](https://github.com/swc-project/swc/commit/1cdfec9f298d0979f40d2be5a227ea4dc973138b))


- **(agents)** Add AGENTS two-pass rules for es crates ([#11634](https://github.com/swc-project/swc/issues/11634)) ([12af4a1](https://github.com/swc-project/swc/commit/12af4a1fcffff0bcefaa5ca766914d1aae2c7847))


- Clarify workaround comment requirement in AGENTS ([#11700](https://github.com/swc-project/swc/issues/11700)) ([e2ad6f6](https://github.com/swc-project/swc/commit/e2ad6f61c882b6b302d886268170560087cd5684))

### Features



- **(bindings)** Enable flow strip support in @swc/core ([#11696](https://github.com/swc-project/swc/issues/11696)) ([93da89a](https://github.com/swc-project/swc/commit/93da89a272408ec5d4cf43d9c087774794661657))


- **(cli)** Enable Flow strip support in swc_cli_impl ([#11705](https://github.com/swc-project/swc/issues/11705)) ([0ea9950](https://github.com/swc-project/swc/commit/0ea99502686a43bf33c397ef47fad344de78abb9))


- **(dbg-swc)** Add flow strip verification command ([#11706](https://github.com/swc-project/swc/issues/11706)) ([77b7854](https://github.com/swc-project/swc/commit/77b7854046b584a933935b9252fd6df183828409))


- **(es)** Add `swc_es_codegen` for `swc_es_ast` ([#11628](https://github.com/swc-project/swc/issues/11628)) ([c282d86](https://github.com/swc-project/swc/commit/c282d8616b4626ba880096e356ad1200108def9e))


- **(es)** Add 2-pass transformer and minifier crates ([#11632](https://github.com/swc-project/swc/issues/11632)) ([f70a4b7](https://github.com/swc-project/swc/commit/f70a4b7c15324a0d7d771e11ff1ab738f964e43b))


- **(es)** Add TypeScript + React transforms and tsc corpus tests ([#11635](https://github.com/swc-project/swc/issues/11635)) ([09a5d8d](https://github.com/swc-project/swc/commit/09a5d8d39f65684f4dc88558b92804dcb19a1c0b))


- **(es/helpers)** Prevent recursive instanceof helper transforms ([#11609](https://github.com/swc-project/swc/issues/11609)) ([cb755a3](https://github.com/swc-project/swc/commit/cb755a3260aac2a1aaeab8ccf0458b783607511b))


- **(es/parser)** Add `with_capacity` for `Capturing` ([#11679](https://github.com/swc-project/swc/issues/11679)) ([60df582](https://github.com/swc-project/swc/commit/60df58288867757038c6eec45ccc54bf1799f10c))


- **(es/parser)** Add flow syntax mode and strip integration ([#11685](https://github.com/swc-project/swc/issues/11685)) ([015bbe8](https://github.com/swc-project/swc/commit/015bbe8759da1a57a33dd8c7791bc835e4150034))


- **(es/parser)** Finish flow strip support for core syntax gaps ([#11689](https://github.com/swc-project/swc/issues/11689)) ([584a12f](https://github.com/swc-project/swc/commit/584a12f6fa15f4beaf030fa6224ba77be1874e0f))


- **(es/parser)** Extend flow declare export strip compatibility ([#11691](https://github.com/swc-project/swc/issues/11691)) ([a8315aa](https://github.com/swc-project/swc/commit/a8315aaea70d2b9dcd5da56b5726190c84ed3036))


- **(es/parser)** Support Flow declare export default interface strip path ([#11692](https://github.com/swc-project/swc/issues/11692)) ([588577c](https://github.com/swc-project/swc/commit/588577c5c2541ae0d4c198648ba74265eb05dc39))


- **(es/parser)** Add Hermes Flow parity harness and fixes ([#11699](https://github.com/swc-project/swc/issues/11699)) ([918b6ac](https://github.com/swc-project/swc/commit/918b6ac1f5ca151aa70b6b5f4fcb2443be80eacb))


- **(es/parser)** Complete Hermes Flow stripping parity ([#11702](https://github.com/swc-project/swc/issues/11702)) ([f041f4c](https://github.com/swc-project/swc/commit/f041f4c2f2c757489a2c1194fe03d890052d131e))


- **(es/proposal)** Add decorators 2023-11 support ([#11686](https://github.com/swc-project/swc/issues/11686)) ([e96eb6a](https://github.com/swc-project/swc/commit/e96eb6a82897f80910e9cf81ae5b0649a0a0855a))


- **(es/react-compiler)** Scaffold SWC port of Babel entrypoint ([#11687](https://github.com/swc-project/swc/issues/11687)) ([4a1d3ce](https://github.com/swc-project/swc/commit/4a1d3ce3175428a4113eda8f4bc7b07ccb18b60f))


- **(es/react-compiler)** Phase1 crate API baseline and fixture harness ([#11690](https://github.com/swc-project/swc/issues/11690)) ([31364dc](https://github.com/swc-project/swc/commit/31364dcb26860e49ff64f60fa60d4b5cd39b199d))


- **(es/react-compiler)** Strict upstream parity finalization (crate-only, WIP) ([#11697](https://github.com/swc-project/swc/issues/11697)) ([a3994aa](https://github.com/swc-project/swc/commit/a3994aa5f853836c528614a89e435fc5eacb7f13))


- **(es/react-compiler)** Advance strict upstream parity ([#11709](https://github.com/swc-project/swc/issues/11709)) ([9b3abe0](https://github.com/swc-project/swc/commit/9b3abe078f86db7e6cc80b7cd1c3c1150c41a71a))


- **(es/react-compiler)** Advance upstream fixture parity pipeline ([#11716](https://github.com/swc-project/swc/issues/11716)) ([33fe6f2](https://github.com/swc-project/swc/commit/33fe6f26aa4a5dcc6542d752632e75b4f3595e7d))


- **(es/semantics)** Add scope analysis and statement-level cfg ([#11623](https://github.com/swc-project/swc/issues/11623)) ([86815b1](https://github.com/swc-project/swc/commit/86815b1e9cecd2c0b67c17c5d4ba2b99f904b355))


- **(es_parser)** Complete parity suite with zero ignores ([#11615](https://github.com/swc-project/swc/issues/11615)) ([ee3fdd5](https://github.com/swc-project/swc/commit/ee3fdd553564a1af8490ff1f2b1d1b74c8574ba9))


- **(es_parser)** Complete internal parser wiring without ecma runtime dep ([#11622](https://github.com/swc-project/swc/issues/11622)) ([1c51891](https://github.com/swc-project/swc/commit/1c518913a5abd64e60fe7fa5c5ece856a2861147))


- **(es_parser)** Expand benchmark corpus ([#11633](https://github.com/swc-project/swc/issues/11633)) ([ff3adef](https://github.com/swc-project/swc/commit/ff3adef43b0b49a611f1f1704400ca20ec1111f3))


- **(react-compiler)** Advance SWC upstream fixture parity ([#11718](https://github.com/swc-project/swc/issues/11718)) ([e8d1696](https://github.com/swc-project/swc/commit/e8d16969b74d21f13b1594ef71ceef3d550d0a59))


- **(swc_es_parser)** Enforce full parity suite and extend grammar surface ([#11611](https://github.com/swc-project/swc/issues/11611)) ([585f7d0](https://github.com/swc-project/swc/commit/585f7d07a44b2508b05d6b07e9fcd83cb5cb7185))


- **(swc_es_parser)** Complete lossless modeling for with/TS module/decorators ([#11613](https://github.com/swc-project/swc/issues/11613)) ([59b1189](https://github.com/swc-project/swc/commit/59b11898fe247382bed44fddfb29c9592050b8bc))


- **(swc_es_parser)** Close parity gaps with full core/large fixture pass-fail parity ([#11614](https://github.com/swc-project/swc/issues/11614)) ([3085f52](https://github.com/swc-project/swc/commit/3085f52a0f2aafc194d01a4394ddce72c455c6a5))


- Complete core parity parser coverage ([#11603](https://github.com/swc-project/swc/issues/11603)) ([18e0edc](https://github.com/swc-project/swc/commit/18e0edce9ebdd50508c9e60f50d1adf5a286e865))

### Performance



- **(es/modules)** Avoid export sort key clones ([#11669](https://github.com/swc-project/swc/issues/11669)) ([e74e17d](https://github.com/swc-project/swc/commit/e74e17dcf2e23ced12e199d05146e88a55b6174f))


- **(es/parser)** Reduce JSX identifier rescan allocations ([#11671](https://github.com/swc-project/swc/issues/11671)) ([f9214fe](https://github.com/swc-project/swc/commit/f9214fed47818f2df75865645ef6a3358300d86a))


- **(es/parser)** Optimize underscore stripping in numeric literal hot path ([#11670](https://github.com/swc-project/swc/issues/11670)) ([874338b](https://github.com/swc-project/swc/commit/874338b77f93b22cebc58d4ec4b43fe02bebb7e2))


- **(es/transformer)** Remove O(n^2) statement mutation hotspots ([#11672](https://github.com/swc-project/swc/issues/11672)) ([bdc24b7](https://github.com/swc-project/swc/commit/bdc24b7fdc006c77f4b5303bf4ff903b71fd8bcb))


- **(es_parser)** Byte-search lexer optimization pass ([#11616](https://github.com/swc-project/swc/issues/11616)) ([607f2db](https://github.com/swc-project/swc/commit/607f2dbba4cdc681447657f07bda10c0533d0d7f))


- **(es_parser)** Reduce lookahead and allocation overhead ([#11673](https://github.com/swc-project/swc/issues/11673)) ([becd9b0](https://github.com/swc-project/swc/commit/becd9b0352db53611cd7ab3f922ff3b1f89d73fe))


- **(ts/fast-strip)** Avoid token capture in default transform path ([#11668](https://github.com/swc-project/swc/issues/11668)) ([06aa0db](https://github.com/swc-project/swc/commit/06aa0db37d19ddec7f3255f92eef84f07c7f2d61))

### Refactor



- **(es/minifier)** Use arguments data from scope ([#11604](https://github.com/swc-project/swc/issues/11604)) ([4738539](https://github.com/swc-project/swc/commit/473853951651a013c896122b88d5fb7db43c2412))

### Testing



- **(es/flow)** Add flow strip corpus correctness test ([#11694](https://github.com/swc-project/swc/issues/11694)) ([cd5ed81](https://github.com/swc-project/swc/commit/cd5ed813da185d8aacc3d9bf7a64acb2e1c32116))


- **(es/parser)** Enforce full ecma fixture parity ([#11637](https://github.com/swc-project/swc/issues/11637)) ([0bf8a46](https://github.com/swc-project/swc/commit/0bf8a4656011bdfeb80afb94fb8f2764739d099e))


- **(es/parser)** Expand flow strip fixture coverage ([#11695](https://github.com/swc-project/swc/issues/11695)) ([e231262](https://github.com/swc-project/swc/commit/e23126212595d32265e0d4478592a15dc9e0ceef))


- **(es_parser)** Add core snapshot suite ([#11617](https://github.com/swc-project/swc/issues/11617)) ([23c56fe](https://github.com/swc-project/swc/commit/23c56fe60f60689994e3cc2b08301886cd0cea65))


- **(es_parser)** De-arenaize ecma_reuse fixture snapshots ([#11639](https://github.com/swc-project/swc/issues/11639)) ([aa6727a](https://github.com/swc-project/swc/commit/aa6727a26dac1a8802ea06d35b5c3ac1ff7633f4))


- **(es_parser)** Recover swc_es_parser benchmark coverage ([#11640](https://github.com/swc-project/swc/issues/11640)) ([0f24ee1](https://github.com/swc-project/swc/commit/0f24ee1dfdea41e7e22218fd3bfc466772d557b7))


- Expand swc_es_parser snapshot suites (ecma-style) ([#11621](https://github.com/swc-project/swc/issues/11621)) ([325170f](https://github.com/swc-project/swc/commit/325170fff9b5c99abe1da19ec63fe6d2d8c6a9bb))

### Ci



- Optimize cargo-test matrix with cargo mono changed ([#11681](https://github.com/swc-project/swc/issues/11681)) ([99e61c4](https://github.com/swc-project/swc/commit/99e61c4cc172b772437dcabcf8f937a8f24dc4bd))

## [swc_core@v58.0.4] - 2026-03-02

### Bug Fixes



- **(malloc)** Fallback to system allocator on linux gnu s390x/powerpc ([#11606](https://github.com/swc-project/swc/issues/11606)) ([e103fac](https://github.com/swc-project/swc/commit/e103facd4451349478efbaf8caaf89294d4780f9))

## [swc_core@v58.0.3] - 2026-03-02

### Ci



- Remove --no-verify flag from cargo mono publish ([02eb5ec](https://github.com/swc-project/swc/commit/02eb5ec20ea24a90c577991d6bb756b346c9c6a3))

## [swc_core@v58.0.2] - 2026-03-02

### Bug Fixes



- **(es/module)** Preserve explicit index.js import path when baseUrl is set ([#11597](https://github.com/swc-project/swc/issues/11597)) ([830dbeb](https://github.com/swc-project/swc/commit/830dbeb44f3bf6faf807808d596d970442b6e6e3))


- **(html/wasm)** Publish @swc/html-wasm for nodejs ([#11601](https://github.com/swc-project/swc/issues/11601)) ([bd443f5](https://github.com/swc-project/swc/commit/bd443f582c553e9d898a1d5e7395abaad60b26d2))

### Documentation



- Add AGENTS note about next-gen ast ([#11592](https://github.com/swc-project/swc/issues/11592)) ([80b4be8](https://github.com/swc-project/swc/commit/80b4be872d85dc82cbb6e84c91fe102d807a2780))


- Add typescript-eslint AST compatibility note ([#11598](https://github.com/swc-project/swc/issues/11598)) ([c7bfebe](https://github.com/swc-project/swc/commit/c7bfebec4fb691e6e49f3c3b7b257be178e7f238))


- Move parser design guidance into AGENTS.md ([#11600](https://github.com/swc-project/swc/issues/11600)) ([e6e91a3](https://github.com/swc-project/swc/commit/e6e91a3d525774fb3453ebda64793d3d253771b5))

### Features



- **(bindings)** Add linux ppc64le and s390x support across npm bindings ([#11602](https://github.com/swc-project/swc/issues/11602)) ([357255d](https://github.com/swc-project/swc/commit/357255d56d4cc61b55be27a4b052f2f3019d018d))


- **(es/ast)** Add runtime arena crate and bootstrap swc_es_ast ([#11588](https://github.com/swc-project/swc/issues/11588)) ([7a06d96](https://github.com/swc-project/swc/commit/7a06d967e43fe2f84078fc241bc655b41450d2c1))


- **(es/parser)** Add `swc_es_parser` ([#11593](https://github.com/swc-project/swc/issues/11593)) ([f11fd70](https://github.com/swc-project/swc/commit/f11fd705ee84909f6b0f984b1b5fc35abf73ec05))

### Ci



- Triage main CI breakage ([#11589](https://github.com/swc-project/swc/issues/11589)) ([075af57](https://github.com/swc-project/swc/commit/075af578c46c0bfdb74c450c157d0e1753024a36))


- Bump cargo-mono to 0.5.0 ([#11605](https://github.com/swc-project/swc/issues/11605)) ([7118713](https://github.com/swc-project/swc/commit/7118713176d7d2c244c1c7c637dbfa7ffa37f167))

<!-- generated by git-cliff -->
