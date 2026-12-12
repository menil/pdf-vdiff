# Changelog

## [0.1.9](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.8...pdf-vdiff-v0.1.9) (2026-12-12)


### Bug Fixes

* stop tightly leaded lines merging into one cluster ([6db49f5](https://github.com/menil/pdf-vdiff/commit/6db49f58dbf3badce52e0c0ec87939ad845ffe5a)), closes [#66](https://github.com/menil/pdf-vdiff/issues/66)

## [0.1.8](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.7...pdf-vdiff-v0.1.8) (2026-12-04)


### Bug Fixes

* remove the unimplemented character granularity option ([540fbb4](https://github.com/menil/pdf-vdiff/commit/540fbb43bc5f54a81ecf1acf3ebe85560fdfc505)), closes [#62](https://github.com/menil/pdf-vdiff/issues/62)

## [0.1.7](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.6...pdf-vdiff-v0.1.7) (2026-11-24)


### Bug Fixes

* **ci:** verify PDFium release digest dynamically from upstream ([3df74ed](https://github.com/menil/pdf-vdiff/commit/3df74ed9f6fe9c590dad85de9763cf845fbd392d))
* report PasswordProtected for encrypted PDFs ([b9b6b68](https://github.com/menil/pdf-vdiff/commit/b9b6b68d75438f4e053634afbbca456f503a88fd)), closes [#63](https://github.com/menil/pdf-vdiff/issues/63)

## [0.1.6](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.5...pdf-vdiff-v0.1.6) (2026-11-07)


### Bug Fixes

* **ci:** set GH_REPO in publish workflow for release checksums ([dd54473](https://github.com/menil/pdf-vdiff/commit/dd544732ca7dbe196d400e38619f52d82a0066f5))
* **packaging:** make generate-assets optional with required-features ([5be7cf3](https://github.com/menil/pdf-vdiff/commit/5be7cf3f66c04cc918e4ce0359d19392c455df11))
* upgrade pdfium to build 8125 and bump pdfium-render ([c14b643](https://github.com/menil/pdf-vdiff/commit/c14b643deece0b02a521bf4979018fdbc39e6282))

## [0.1.5](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.4...pdf-vdiff-v0.1.5) (2026-11-07)


### Features

* **ci:** package self-contained release binaries with bundled PDFium ([3d32bfc](https://github.com/menil/pdf-vdiff/commit/3d32bfc74f367e75c71aed002963b89db5cb15da))
* **packaging:** add cargo-binstall support ([1eb86c4](https://github.com/menil/pdf-vdiff/commit/1eb86c462981e88c52da88cc73f58312055fc2f9))


### Bug Fixes

* **ci:** use auto provider for automated fallback in PR review workflow ([227575c](https://github.com/menil/pdf-vdiff/commit/227575c6902092f4801e7fe1f5fe14701cf0ad4c))

## [0.1.4](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.3...pdf-vdiff-v0.1.4) (2026-10-23)


### Bug Fixes

* **nix:** pin shell.nix nixpkgs to flake.lock revision ([103c17a](https://github.com/menil/pdf-vdiff/commit/103c17aa2af68a75227b78d2ed3500237ebd5f86))
* **nix:** use rustc.llvmPackages.llvm for coverage tools ([b7cf67b](https://github.com/menil/pdf-vdiff/commit/b7cf67b3d976d9f46d2bffe542195dc648e16038))

## [0.1.3](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.2...pdf-vdiff-v0.1.3) (2026-09-22)


### Bug Fixes

* **ci:** handle empty release PR output and add workflow_dispatch ([5b7a4a6](https://github.com/menil/pdf-vdiff/commit/5b7a4a65eea869e2f19ea125aa4a18836dcdeb04))

## [0.1.2](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.1...pdf-vdiff-v0.1.2) (2026-09-22)


### Bug Fixes

* sync man page for v0.1.1 and automate release asset generation ([25d8121](https://github.com/menil/pdf-vdiff/commit/25d81218cb86a5bbee342158536685d778118b29))

## [0.1.1](https://github.com/menil/pdf-vdiff/compare/pdf-vdiff-v0.1.0...pdf-vdiff-v0.1.1) (2026-09-21)


### Features

* **assets:** add generator binary and output man/completion files ([c5d0113](https://github.com/menil/pdf-vdiff/commit/c5d01131b345b905045516b664fa6f8a57b04fe7))
* **cli:** add clap_complete and clap_mangen dependencies and flags ([a0146f4](https://github.com/menil/pdf-vdiff/commit/a0146f40bf66d5306af4c9ba9abe4b460177a02c))
* **cli:** implement CLI interface, exit codes, and viewer launcher ([3091cdb](https://github.com/menil/pdf-vdiff/commit/3091cdb436819bca329d6df426b7e11f3d51f99f))
* **cluster:** implement spatial clustering and reading-order sort ([2eec315](https://github.com/menil/pdf-vdiff/commit/2eec3155c3cf2431af075f8f78402437b673bb11))
* **diff:** implement hierarchical 2-pass sequence diff engine ([8325155](https://github.com/menil/pdf-vdiff/commit/832515541300ebd3cdfca0f7af0d26319db1e466))
* isolate punctuation changes in diff highlighting ([2441752](https://github.com/menil/pdf-vdiff/commit/2441752232ad1508ed9115cee01865b69a57331d))
* **layout:** implement canvas layout and coordinate projections ([1f32ce4](https://github.com/menil/pdf-vdiff/commit/1f32ce404e70e5aa98dfeda9314bcc36eeee08cf))
* **models:** implement core geometric models, themes, and errors ([a1da58f](https://github.com/menil/pdf-vdiff/commit/a1da58f5853832584cfb81f6e8a9664ae661a6f7))
* **nix:** add Nix Flake support and modular package derivations ([243c9a0](https://github.com/menil/pdf-vdiff/commit/243c9a09b955223d9faab165b2448ca1a0b2e725))
* **nix:** install man page and shell completions via package.nix ([a1ce0cd](https://github.com/menil/pdf-vdiff/commit/a1ce0cd94c0a8544a4717473984acee06bd768d0))
* **pdf:** implement PDFium extraction adapter and vector compositor ([6172569](https://github.com/menil/pdf-vdiff/commit/6172569fc52a5539b4a1c6cf491b9278092dd32f))
* render tight text-only highlights in compositor ([2b19ad5](https://github.com/menil/pdf-vdiff/commit/2b19ad52f986f7f78ae2f0c5f467b3eb00836bf3))
* **scaffold:** initialize Rust toolchain and Cargo layout ([734b529](https://github.com/menil/pdf-vdiff/commit/734b5293dd36ff70eb79dd64d64fe5d472a9378d))
* stream word tokens directly in diff engine ([ee90ecb](https://github.com/menil/pdf-vdiff/commit/ee90ecbfcdf9687493eb383243df0c31c2916c82))
* **tests:** add synthetic fixtures, integration suite, and coverage ([e37bc3f](https://github.com/menil/pdf-vdiff/commit/e37bc3f282d21847e078c0424cea75be94d1b8f0))


### Bug Fixes

* **ci:** allow idempotent publish runs on unversioned main commits ([2edddc7](https://github.com/menil/pdf-vdiff/commit/2edddc7f91073975ba191802e68afe9f360d2048))
* **ci:** fix release trigger condition for published crate ([568ddd4](https://github.com/menil/pdf-vdiff/commit/568ddd4339569a8c35f24488e4fdaa5374cd7841))
* code scanning alert no. 1: Workflow does not contain permissions ([81e0597](https://github.com/menil/pdf-vdiff/commit/81e0597f115c679dbc33b4b9aed57d89b1ac91af))
