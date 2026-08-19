# Brolang

> **Brolang — a sigma-certified programming language for the terminally online.**

Brolang is a real, functional programming language written in Rust where every
keyword sounds like it fell out of a TikTok comment section. Underneath the
absurd vocabulary is a serious little compiler front-end and a tree-walking
interpreter: a handwritten lexer, a recursive-descent parser, a proper AST, and
an interpreter with scoping, functions, recursion, and a standard library.

The engineering is not stupid. The language very much is.

```
sigma aura = 100 bro

rizz mog(a, b) bro
    gyatt a + b bro
end bro

skibidi aura > 0 bro
    print("sigma aura detected") bro
    aura = aura - 1 bro
end bro

if sus(aura) bro
    touch_grass() bro
end bro
```

## Why does this exist?

Because it is 2026, and the people demanded a language that compiles their
cope. Also as an exercise in building a small interpreter in Rust: the syntax is
dumb on purpose, but lexer, parser, AST, interpreter, tests, and docs are all
built the way a boring, responsible project would be built.

## Installation

You need a recent Rust toolchain (we build with Rust 1.97+, edition 2024). No
external crates, no dependencies, no node_modules, no aurora borealis.

### Prebuilt binaries (fastest)

The quick way: download the prebuilt binary for your platform from
[Releases](https://github.com/PrathamGhaywat/brolang/releases).

**unix (linux / macos):**

```bash
curl -fsSL https://raw.githubusercontent.com/PrathamGhaywat/brolang/main/scripts/install.sh | sh
```

**windows (powershell):**

```powershell
irm https://raw.githubusercontent.com/PrathamGhaywat/brolang/main/scripts/install.ps1 | iex
```

The install script grabs a prebuilt binary from the latest GitHub release, and
falls back to `cargo install` when no prebuilt matches your platform. Set
`BROLANG_INSTALL_DIR` to pick an install directory.

### From source

```bash
git clone https://github.com/PrathamGhaywat/brolang.git
cd brolang
cargo build --release
```

The binary lands at `target/release/brolang`. Release builds use `lto = "fat"`,
`codegen-units = 1`, `panic = "abort"`, and `strip = "symbols"` for a small,
fast, single-file binary.

## Running programs

```bash
# run a .bro file
cargo run -- examples/hello.bro

# enter the REPL
cargo run

# enter the REPL with maximum performance (vibes)
cargo run -- --locked-in

# help and version
cargo run -- --help
cargo run -- --version
```

The REPL persists variables and functions between lines and keeps prompting
until you close open blocks:

```
Brolang v0.1.0 — a sigma-certified programming language for the terminally online.
type 'exit' to leave, 'help' for a vibe check.

bro> sigma x = 10 bro
bro> print(x) bro
10
bro> print(mog(10, 20)) bro
20
bro> exit bro
later bro
```

## Language syntax

Every statement ends with `bro`. Block-opening statements end with `bro` too,
and blocks close with `end bro`.

| What | Brolang |
|------|---------|
| Variable declaration | `sigma x = 10 bro` |
| Assignment | `x = x + 1 bro` |
| Function declaration | `rizz add(a, b) bro ... end bro` |
| Return | `gyatt a + b bro` |
| While loop | `skibidi x > 0 bro ... end bro` |
| If / else | `if x > 0 bro ... else bro ... end bro` |
| Logical NOT | `bruh x` |
| And / or | `a and b`, `a or b` |
| Comment | `brainrot this line is ignored` |
| Also comments | `// and # work too` |

### Values

Numbers (f64, so `6_7` is a valid literal that equals `67`), strings, booleans,
arrays, and `null`. Truthiness: `false`, `0`, `""`, `null`, and empty arrays are
falsy; everything else is truthy.

```
sigma n = 6_7 bro
sigma s = "locked in" bro
sigma b = true bro
sigma arr = [1, 2, 3] bro
sigma nothing = null bro
```

### Operators

`+` `-` `*` `/` `%`, unary `-`, comparisons `>` `>=` `<` `<=` `==` `!=`, and
logical `and` / `or` (short-circuiting). `+` adds numbers or concatenates when
either side is a string. Division or modulo by zero raises a runtime error
(bro is cooked).

### Keywords

| Keyword | Meaning |
|---------|---------|
| `sigma` | declare a variable |
| `rizz` | declare a function (`rizz name(...)` as an expression calls the string-conversion builtin) |
| `gyatt` | return |
| `skibidi` | while loop |
| `if` / `else` / `end` | conditionals and block closing |
| `bro` | statement terminator |
| `bruh` | logical NOT |
| `and` / `or` | logical operators |
| `brainrot` | line comment |
| `null` | the void |
| `true`, `false` | the truth |
| `based`, `no_cap`, `bet`, `W` | also `true` |
| `cringe`, `cap`, `L` | also `false` |

## Standard library

All of it actually works.

| Builtin | What it does |
|---------|--------------|
| `print(...)` / `yap(...)` | print space-joined values |
| `rizz(x)` | convert a value to a string |
| `aura(x)` | convert to a number (`"42"` → `42`, `true` → `1`) |
| `mog(a, b)` | max |
| `fanum_tax(a, b)` | `a - b` |
| `diff(a, b)` | `abs(a - b)` |
| `abs(x)` | absolute value |
| `len(x)` | string length or array length |
| `push(arr, x)` | append to an array (in place) |
| `pop(arr)` | remove and return the last element |
| `sus(x)` | truthiness |
| `cooked(x)` / `delulu(x)` | `not sus(x)` |
| `mew(x)` / `looksmax(x)` / `glaze(x)` | identity, but confident |
| `input()` | read a line from stdin |
| `rng()` | random float in `[0, 1)` |
| `touch_grass()` | prints `go outside bro` |
| `lock_in()` | does nothing, with great focus |
| `let_him_cook()` | prints `LET HIM COOK.` |
| `sigma_grindset()` | motivational content |
| `six_seven()` | prints `bro is 6'7 and this function serves no purpose`. it has no purpose |
| `ratio(x)` | prints `L + ratio` if truthy, else `W` |
| `crashout()` | raises a runtime error. do not recover |

## Errors

Errors are technically useful and terminally online. They always include a
line and column.

```
PARSE ERROR: You really forgot your bro?
  at line 3, column 1
  expected 'bro', got end of file

RUNTIME ERROR: Bro is cooked.
  at line 7, column 12
  division by zero
```

A few classics:

- `unknown keyword` → *Who invited 'foo' bro?*
- `undefined variable` → *That variable has negative aura.*
- `unexpected token` → *What the skibidi are you doing?*
- `div by zero` → *Bro is cooked.*
- `return at top level` → *Bro is gyatting where he shouldn't.*
- infinite loop → *Bro got stuck in the skibidi.*

## Examples

`examples/` contains progressively unhinged programs, all of which run:

| File | Shows |
|------|-------|
| `hello.bro` | the basics |
| `variables.bro` | declarations, strings, reassignment |
| `math.bro` | arithmetic, `6_7`, `mog`, `fanum_tax` |
| `conditions.bro` | `if` / `else`, `bruh`, `sus`, boolean aliases |
| `loops.bro` | `skibidi` loops |
| `functions.bro` | `rizz` + `gyatt` |
| `fibonacci.bro` | recursion, loops, string concat |
| `brainrot.bro` | maximum brainrot, fully functional |

## Documentation

The full documentation site lives in [`sites/`](sites/README.md): a small,
dependency-free static site with the language reference, standard library,
examples, and error catalogue. Open `sites/index.html` in a browser, or:

```bash
python3 -m http.server 8000 --directory sites
# http://localhost:8000
```

## Architecture

```
Source Code
    ↓
Lexer            src/lexer.rs, src/token.rs   turns text into tokens
    ↓
Parser           src/parser.rs                recursive descent → AST
    ↓
AST              src/ast.rs
    ↓
Interpreter      src/interpreter.rs           tree-walking evaluator
    ↓
Output           print/yap/etc. via src/builtins.rs
```

- `src/value.rs` — the runtime value model (numbers, strings, bools, arrays,
  null) and truthiness/equality rules.
- `src/env.rs` — scoped environments (a stack of maps). Functions get their own
  scope; assigning an outer variable mutates it in place.
- `src/error.rs` — the one error type with a `joke` and a `note`.
- `src/repl.rs` — the REPL, including block detection so multi-line
  `rizz`/`skibidi`/`if` bodies just work.
- `src/main.rs` — CLI entry point.
- `src/lib.rs` — the public API (`brolang::run`, `brolang::compile`, etc.),
  shared by the CLI and the test suite.

Functions are not first-class values yet; they live in a function table and are
called by name. Recursion works. Arrays are reference-counted, so `push`/`pop`
mutate in place.

### Safety rails

- A step limit (`100,000,000`) turns infinite loops into a runtime error
  instead of a hang.
- The REPL re-uses one interpreter, so state persists between lines, but each
  top-level `cargo run` starts fresh.

## Tests

```bash
cargo test
```

The suite covers the lexer, parser, AST, interpreter, scoping, recursion,
builtins, runtime errors, brainrot keywords, `bro` termination, and the REPL's
block-buffering behavior.

### CI

GitHub Actions runs on every push and pull request across `ubuntu-latest`,
`windows-latest`, and `macos-latest`: `cargo fmt --check`, clippy with
`-D warnings`, `cargo test --all-targets`, a release build, and smoke-testing
the examples. Pushing a `v*` tag triggers the release workflow, which builds
and attaches prebuilt binaries for Linux (x86_64 + aarch64), Windows (x86_64),
and macOS (x86_64 + aarch64).

## How to contribute

1. Clone, build, run the tests, read `examples/`.
2. Add a feature the way you would to any real language: lexer token → parser
   rule → AST node → interpreter case → builtin → example → test → README.
3. Every contribution must be technically correct first and funny second. If
   something is broken, it is not funny.
4. Keep the zero-dependency policy. The only crate we import is the Rust
   standard library, and that's how we like it.

## License

MIT. See [LICENSE](LICENSE). Legally sound, but the language remains a joke —
go outside bro.
