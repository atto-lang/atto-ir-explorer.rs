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
