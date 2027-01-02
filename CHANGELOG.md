## What's Changed in 0.16.0
* Release version v0.16.0 by @Mcdostone in [#227](https://github.com/Mcdostone/nom-kconfig/pull/227)
* test: guard some tests with features by @Mcdostone
* fix: do not expand variables used in function calls as parameters by @Mcdostone
* ci: allow semver-checks to find breaking changes, even with recent releases by @Mcdostone
* chore: Release version v0.16.0 by @Mcdostone
* Changelog for v0.15.0 by @github-actions[bot] in [#224](https://github.com/Mcdostone/nom-kconfig/pull/224)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.15.0...v0.16.0

## What's Changed in 0.15.0
* Release 0.15.0 by @Mcdostone in [#217](https://github.com/Mcdostone/nom-kconfig/pull/217)
* test: add a compat scenario for prompts without quotes by @Mcdostone
* fix: do not parse a comment after a type as a prompt by @Mcdostone
* test: parse PX4 in the integration tests by @Mcdostone
* feat: keep the selected view in the playground link by @Mcdostone
* build(deps): bump walkdir from 2.5.1 to 3.1.1 by @dependabot[bot]
* build(deps): bump CodSpeedHQ/action from 5.8.1 to 5.8.3 by @dependabot[bot]
* build(deps): bump actions/attest from 4.2.0 to 4.2.2 by @dependabot[bot]
* build(deps): bump taiki-e/install-action from 2.86.7 to 2.91.8 by @dependabot[bot] in [#223](https://github.com/Mcdostone/nom-kconfig/pull/223)
* build(deps): bump raven-actions/actionlint from 2.1.0 to 2.3.0 by @dependabot[bot] in [#222](https://github.com/Mcdostone/nom-kconfig/pull/222)
* Changelog for v0.14.0 by @github-actions[bot] in [#216](https://github.com/Mcdostone/nom-kconfig/pull/216)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.14.0...v0.15.0

## What's Changed in 0.14.0
* release 0.14.0 by @Mcdostone in [#191](https://github.com/Mcdostone/nom-kconfig/pull/191)
* chore: ignore the .claude directory by @Mcdostone
* chore: update shiki and rustix by @Mcdostone
* ci: let Dependabot update the playground dependencies by @Mcdostone
* refactor: bind the playground parser with wasm-bindgen by @Mcdostone
* feat: show the Rust debug output in the playground by @Mcdostone
* feat: make glob-wildcard independent from named-choice by @Mcdostone
* feat: add Open Graph tags to the playground by @Mcdostone
* fix: address the SonarCloud findings on the redesigned playground by @Mcdostone
* feat: redesign the playground by @Mcdostone
* ci: address the SonarCloud findings on the workflows by @Mcdostone
* fix: address the SonarCloud findings on the playground by @Mcdostone
* ci: build the playground on every push by @Mcdostone
* refactor: use Parser in the playground by @Mcdostone
* feat: add a web playground by @Mcdostone
* refactor: reuse the shared parsing function in download_and_parse by @Mcdostone
* ci: use the self-repository syntax for reusable workflows by @Mcdostone
* feat!: add a Parser struct by @Mcdostone
* test: copy the scenario next to the generated files by @Mcdostone
* test: compare scenarios with the reference Kconfig parsers by @Mcdostone
* refactor: split long expressions when expanding lines by @Mcdostone
* test: compare the whole message of external function errors by @Mcdostone
* fix: keep the message of functions failing in expanded text by @Mcdostone
* fix: accept function calls as range bounds by @Mcdostone
* feat: replace external function calls with rust functions by @Mcdostone
* chore: do not look for typos in the linux kernel by @Mcdostone
* refactor: remove unreachable branches when parsing symbols by @Mcdostone
* test: cover the raw value of variable assignments by @Mcdostone
* test: benchmark the parser against Linux 7.4 by @Mcdostone
* test: cover errors, file variables and relative sources by @Mcdostone
* test: cover the parsing and display of double-quoted macros by @Mcdostone
* test: cover function parameters, macro comparisons and malformed strings by @Mcdostone
* fix: remove extra parenthesis when displaying a double-quoted macro by @Mcdostone
* refactor: restrict menu attributes to the ones allowed in a menu by @Mcdostone
* test: cover the display of depends on, range, tristate and kconfiglib types by @Mcdostone
* ci: replace third-party Rust actions with rustup and cargo by @Mcdostone
* ci: move min publish age to the cargo config by @Mcdostone
* ci: bump plumber to v0.7.38 by @Mcdostone
* ci: rely only on CodSpeed for benchmarks by @Mcdostone
* ci: update GA by @Mcdostone
* fix: allow comments and strings to spread on multiple lines by @Mcdostone
* test: trying proptest and fuzzing by @Mcdostone
* build(deps): bump houseabsolute/actions-rust-cross by @dependabot[bot]
* build(deps): bump zizmorcore/zizmor-action from 0.5.6 to 0.6.2 by @dependabot[bot]
* build(deps): bump actions/checkout from 7.0.0 to 7.0.1 by @dependabot[bot]
* build(deps): bump obi1kenobi/cargo-semver-checks-action from 2.8 to 2.9 by @dependabot[bot]
* build(deps): bump taiki-e/install-action from 2.85.1 to 2.86.7 by @dependabot[bot]
* chore: update dependencies by @Mcdostone
* ci: add cooldown of 7 days on `cargo update` by @Mcdostone
* ci: detect parsing regressions with CodSpeed by @Mcdostone in [#201](https://github.com/Mcdostone/nom-kconfig/pull/201)
* ci: detect parsing regressions with CodSpeed by @Mcdostone
* Changelog for v0.13.0 by @github-actions[bot] in [#190](https://github.com/Mcdostone/nom-kconfig/pull/190)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.13.0...v0.14.0

## What's Changed in 0.13.0
* release 0.13.0 by @Mcdostone in [#171](https://github.com/Mcdostone/nom-kconfig/pull/171)
* build: update dependencies by @Mcdostone
* fix `parse_first_word` function when dealing with expressions like 'PANEL_PROFILE="0" && PANEL_LCD="1" && PANEL_LCD_PROTO="0"' by @Mcdostone
* build(deps): bump taiki-e/install-action from 2.79.11 to 2.85.1 by @dependabot[bot]
* build(deps): bump EmbarkStudios/cargo-deny-action from 2.0.19 to 2.1.1 by @dependabot[bot]
* build(deps): bump actions/attest from 4.1.0 to 4.2.0 by @dependabot[bot]
* build(deps): bump actions-rust-lang/setup-rust-toolchain by @dependabot[bot]
* build(deps): bump codecov/codecov-action from 6.0.1 to 7.0.0 by @dependabot[bot]
* build(deps): bump actions/checkout from 6.0.2 to 7.0.0 by @dependabot[bot]
* build(deps): bump rust-lang/crates-io-auth-action from 1.0.4 to 1.0.5 by @dependabot[bot]
* build(deps): bump getplumber/plumber from 0.3.27 to 0.3.71 by @dependabot[bot]
* ci: new workflow for documentation tests by @Mcdostone
* packaging: update fedora packaging for release 0.12.0 by @julianbraha
* add patch to remove criterion when packaging for fedora by @julianbraha
* move packaging to packaging/ by @julianbraha
* docs: add SECURITY.md by @Mcdostone
* ci: fix zizmor warnings by @Mcdostone
* Changelog for v0.12.0 by @github-actions[bot] in [#169](https://github.com/Mcdostone/nom-kconfig/pull/169)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.12.0...v0.13.0

## What's Changed in 0.12.0
* ci: fix CI to publish the crate by @Mcdostone in [#170](https://github.com/Mcdostone/nom-kconfig/pull/170)
* chore: Release version v0.12.0 by @Mcdostone in [#154](https://github.com/Mcdostone/nom-kconfig/pull/154)
* fix: 'depends on' can have a if condition by @Mcdostone
* test: fix doctests by @Mcdostone
* ci: update dependencies by @Mcdostone
* examples: add tracing as dev-dep by @julianbraha
* build: update rust dependencies by @Mcdostone
* build(deps): bump zizmorcore/zizmor-action from 0.5.3 to 0.5.6 by @dependabot[bot]
* build(deps): bump actions-rust-lang/setup-rust-toolchain by @dependabot[bot]
* build(deps): bump crate-ci/typos from 1.45.1 to 1.46.3 by @dependabot[bot]
* build(deps): bump EmbarkStudios/cargo-deny-action from 2.0.17 to 2.0.19 by @dependabot[bot]
* build(deps): bump codecov/codecov-action from 6.0.0 to 6.0.1 by @dependabot[bot]
* use RC for scoping by @julianbraha
* ci: add plumber to GA by @Mcdostone
* ci: use immutable tags for GA by @Mcdostone
* style: rename the rust feature to glob-wildcard by @Mcdostone
* rename coreboot feature to glob_wildcard by @julianbraha
* ci: trying to secure the CI by @Mcdostone
* chore: Release version v0.12.0 by @Mcdostone
* Changelog for v0.11.0 by @github-actions[bot] in [#153](https://github.com/Mcdostone/nom-kconfig/pull/153)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.11.0...v0.12.0

## What's Changed in 0.11.0
* chore: Release version v0.11.0 by @Mcdostone
* feat: support for the kconfiglib by @Mcdostone
* add debug feature: enables tracing by @julianbraha
* ci: trying to secure CI by @Mcdostone
* Changelog for v0.10.0 by @github-actions[bot] in [#140](https://github.com/Mcdostone/nom-kconfig/pull/140)
* build(deps): bump rust-lang/crates-io-auth-action from 1.0.3 to 1.0.4 by @dependabot[bot] in [#139](https://github.com/Mcdostone/nom-kconfig/pull/139)
* build(deps): bump codecov/codecov-action from 5.5.4 to 6.0.0 by @dependabot[bot] in [#138](https://github.com/Mcdostone/nom-kconfig/pull/138)
* build(deps): bump bnjbvr/cargo-machete from db87f5ee388b462ee8c4311742246d599b78a00a to ac30a525c0a8d163a92d727b3ff079ee3f6ecb08 by @dependabot[bot] in [#137](https://github.com/Mcdostone/nom-kconfig/pull/137)

### New Contributors
* @julianbraha made their first contribution

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.10.0...v0.11.0

## What's Changed in 0.10.0
* Develop by @Mcdostone in [#136](https://github.com/Mcdostone/nom-kconfig/pull/136)
* test: new integration test for linux-next by @Mcdostone
* build: update deps by @Mcdostone
* fix: move some specific coreboot feature to the core library regarding compare.rs by @Mcdostone
* ci: remove useless packages installation by @Mcdostone
* Changelog for v0.9.0 by @github-actions[bot] in [#134](https://github.com/Mcdostone/nom-kconfig/pull/134)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.9.0...v0.10.0

## What's Changed in 0.9.0
* chore: Release version v0.9.0 by @Mcdostone
* refactor: breaking change in the way I deal with constant symbols and non constant symbols by @Mcdostone
* fix: allow hyphens in non constant symbols by @Mcdostone
* Changelog for v0.8.0 by @github-actions[bot] in [#129](https://github.com/Mcdostone/nom-kconfig/pull/129)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.8.0...v0.9.0

## What's Changed in 0.8.0
* chore: Release version v0.8.0 by @Mcdostone
* ci: trying to improve security of the CI pipeline by @Mcdostone
* feat: support of coreboot syntax with a rust feature 'coreboot' by @Mcdostone
* refactor: allow to specify the root dir in `parse_file.rs` by @Mcdostone
* Changelog for v0.7.0 by @github-actions[bot] in [#122](https://github.com/Mcdostone/nom-kconfig/pull/122)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.7.0...v0.8.0

## What's Changed in 0.7.0
* develop by @Mcdostone in [#113](https://github.com/Mcdostone/nom-kconfig/pull/113)
* fix: strings are delimited by single or double quotes by @Mcdostone
* test: fix doc-tests by @Mcdostone
* build(deps): bump raven-actions/actionlint from 2.1.0 to 2.1.1 by @dependabot[bot] in [#114](https://github.com/Mcdostone/nom-kconfig/pull/114)
* Changelog for v0.6.0 by @github-actions[bot] in [#112](https://github.com/Mcdostone/nom-kconfig/pull/112)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.6.0...v0.7.0

## What's Changed in 0.6.0
* Develop by @Mcdostone in [#111](https://github.com/Mcdostone/nom-kconfig/pull/111)
* chore: Release version v0.6.0 by @Mcdostone
* fix: constant and non-constant symbols were wrong by @Mcdostone
* build(deps): bump raven-actions/actionlint from 2.0.1 to 2.1.0 by @dependabot[bot]
* ci: fix changelog.yml by @Mcdostone
* Changelog for v by @github-actions[bot] in [#106](https://github.com/Mcdostone/nom-kconfig/pull/106)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.5.0...v0.6.0

## What's Changed in 0.5.0
* Develop by @Mcdostone in [#102](https://github.com/Mcdostone/nom-kconfig/pull/102)
* build: update dependencies by @Mcdostone
* feat: new attribute 'transitional' by @Mcdostone
* fix: Parsing the help attribute is more complex that I thought #101 by @Mcdostone
* update GA checkout by @Mcdostone
* Changelog for v by @github-actions[bot] in [#87](https://github.com/Mcdostone/nom-kconfig/pull/87)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.4.0...v0.5.0

## What's Changed in v0.4.0
* test: unit tests for `depends on` for menu, unit tests for `set_vars`… by @Mcdostone in [#78](https://github.com/Mcdostone/nom-kconfig/pull/78)
* build: update dependencies by @Mcdostone
* build(deps): bump criterion from 0.5.1 to 0.7.0 by @dependabot[bot]
* build(deps): bump afl from 0.15.17 to 0.15.20 by @dependabot[bot]
* build(deps): bump raven-actions/actionlint from 2.0.0 to 2.0.1 by @dependabot[bot]
* build(deps): bump actions/checkout from 4 to 5 by @dependabot[bot]
* docs: example of how to specify variables when parsing kconfig files by @Mcdostone
* fix: typos in CHANGELOG.md by @Mcdostone
* test: unit tests for `depends on` for menu, unit tests for `set_vars` method by @Mcdostone
* Changelog for v by @github-actions[bot] in [#77](https://github.com/Mcdostone/nom-kconfig/pull/77)

## New Contributors
* @github-actions[bot] made their first contribution in [#77](https://github.com/Mcdostone/nom-kconfig/pull/77)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.3.0...v0.4.0

## What's Changed in v0.3.0

* @garikello3d made their first contribution

* ci: fix GA workflow by @Mcdostone
* Develop by @Mcdostone in [#64](https://github.com/Mcdostone/nom-kconfig/pull/64)
* ci: configure typos by @Mcdostone
* fix: fix doctests by @Mcdostone
* build: update dependencies by @Mcdostone
* feat: format code, update GA workflows by @Mcdostone
* feat: update `nom` by @Mcdostone
* test: add another unit test for `parse_help` by @Mcdostone
* trim newline around the parsed help text by @Vollbrecht
* modify test to reflect multi newline possibility by @Vollbrecht
* fix helptext parsing across paragraph's by @Vollbrecht
* ci: improve the CI by @Mcdostone
* fix: change type of error when parsing `help` by @Mcdostone
* fix: update dependencies by @Mcdostone
* clippy by @Vollbrecht
* rework help parsing by @Vollbrecht
* Ability to specify variables that included sources file depend on by @garikello3d

## New Contributors
* @Vollbrecht made their first contribution
* @ made their first contribution

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.2.1...v0.3.0

## What's Changed in v0.2.1
* chore: Release by @Mcdostone
* ci: fix CI by @Mcdostone
* build: update regex crate by @Mcdostone
* Bump codecov/codecov-action from 4 to 5 by @dependabot[bot] in [#54](https://github.com/Mcdostone/nom-kconfig/pull/54)
* fix: new case when parsing function by @Mcdostone in [#58](https://github.com/Mcdostone/nom-kconfig/pull/58)
* Bump serde from 1.0.207 to 1.0.208 by @dependabot[bot] in [#45](https://github.com/Mcdostone/nom-kconfig/pull/45)
* update README.md by @Mcdostone
* Bump serde from 1.0.198 to 1.0.202 by @dependabot[bot] in [#34](https://github.com/Mcdostone/nom-kconfig/pull/34)
* Bump codecov/codecov-action from 3 to 4 by @dependabot[bot] in [#31](https://github.com/Mcdostone/nom-kconfig/pull/31)
* build: update dependencies by @Mcdostone
* Bump serde from 1.0.195 to 1.0.198 by @dependabot[bot] in [#29](https://github.com/Mcdostone/nom-kconfig/pull/29)
* Bump regex from 1.10.2 to 1.10.4 by @dependabot[bot] in [#26](https://github.com/Mcdostone/nom-kconfig/pull/26)
* Bump walkdir from 2.4.0 to 2.5.0 by @dependabot[bot] in [#27](https://github.com/Mcdostone/nom-kconfig/pull/27)
* Bump afl from 0.15.1 to 0.15.4 by @dependabot[bot] in [#28](https://github.com/Mcdostone/nom-kconfig/pull/28)
* Bump afl from 0.14.3 to 0.15.1 by @dependabot[bot] in [#21](https://github.com/Mcdostone/nom-kconfig/pull/21)
* Bump serde from 1.0.189 to 1.0.195 by @dependabot[bot] in [#23](https://github.com/Mcdostone/nom-kconfig/pull/23)
* ci: Test the library with rust stable, nightly and msrv by @Mcdostone in [#14](https://github.com/Mcdostone/nom-kconfig/pull/14)
* ci: Update dependencies by @Mcdostone
* Bump actions/checkout from 3 to 4 by @dependabot[bot] in [#8](https://github.com/Mcdostone/nom-kconfig/pull/8)
* ci: fix benchmark by @Mcdostone
* Feature/dependabot by @Mcdostone in [#7](https://github.com/Mcdostone/nom-kconfig/pull/7)
* ci: add dependabot by @Mcdostone
* refactor: Update dependencies, github workflow for benchmark by @Mcdostone
* ci: github workflow for benchmark by @Mcdostone
* ci: github workflow for benchmark by @Mcdostone in [#6](https://github.com/Mcdostone/nom-kconfig/pull/6)
* ci: github workflow for benchmark by @Mcdostone
* ci: new CI workflow for auditing dependencies by @Mcdostone in [#5](https://github.com/Mcdostone/nom-kconfig/pull/5)

## New Contributors
* @dependabot[bot] made their first contribution in [#54](https://github.com/Mcdostone/nom-kconfig/pull/54)

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/v0.2.0...v0.2.1

## What's Changed in v0.2.0
* chore: Release by @Boat
* feat: documentation README, small optimisations… by @Mcdostone in [#4](https://github.com/Mcdostone/nom-kconfig/pull/4)
* update ci by @Mcdostone
* update README.md and github actions by @Mcdostone
* update criterion by @Mcdostone

## New Contributors
* @Boat made their first contribution

**Full Changelog**: https://github.com/Mcdostone/nom-kconfig/compare/0.1.0...v0.2.0

## What's Changed in 0.1.0
* add License by @Mcdostone
* update dependencies by @Mcdostone
* update readme by @Mcdostone
* prepare for release by @Mcdostone
* fix choice by @Mcdostone
* clippy by @Mcdostone
* clippy by @Mcdostone
* remove macros by @Mcdostone
* trying to stabilize the API by @Mcdostone
* more unit tests by @Mcdostone
* attempts to improve code coverage by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* ok by @Mcdostone
* update by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update by @Mcdostone
* update README.md by @Mcdostone
* update README.md by @Mcdostone
* update README.md by @Mcdostone
* update README.md by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* update README.md by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* ok by @Mcdostone
* update README.md by @Mcdostone
* first commit by @Mcdostone

## New Contributors
* @Mcdostone made their first contribution

<!-- generated by git-cliff -->
