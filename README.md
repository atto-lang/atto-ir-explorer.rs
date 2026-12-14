# Inspect normalized IR basic blocks

List instructions and outgoing targets of one named basic block from a normalized IR export. Validate block declarations and cross-references before inspection.

## Input

Use `block NAME`, `insn BLOCK OPCODE [OPERANDS...]` and `edge SOURCE TARGET`. Pass the requested block name.

## Run

```sh
cargo run --locked -- entry < examples/input.txt
```

Expected stdout:

```text
entry:
  add %a %b
  br done
successors: done
```

Run the tests with `cargo test --locked`.

## Current scope

This explorer uses a small interchange format. Compiler adapters for AST, HIR, LLVM or machine code are future work.

This project covers the scope proposed under `atto-inspect.rs`.

## Input limits

Standard input is limited to 1 MiB.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang intermediate representation exploration CLI.

### Responsibilities

Inspect compiler IR, control-flow graphs and lowering stages.

### Command-line interface

Target launcher interface:

```bash
atto ir --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-ir-explorer.rs |
| Language | Rust |
| Category | compiler |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, compiler |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
