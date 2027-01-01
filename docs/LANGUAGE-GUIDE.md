# VYRON language guide (0.15.x)

This guide documents the currently implemented language surface. It is not a stable 1.0 specification.

## Values and bindings

Supported primitive types are `int`, `string`, `bool`, `array` and `unit`. Types may be inferred or annotated.

```vy
let title: string = "VYRON"
mut count: int = 3
count = count + 1
let ready = true
let values: array = [1, 2, 3]
```

Bindings declared with `let` are immutable; `mut` bindings can be reassigned without changing their runtime type.

## Functions

```vy
fn add(a: int, b: int) -> int {
    return a + b
}

fn main() {
    print(add(2, 3))
}
```

Function parameter and return annotations are optional. Runtime checks enforce annotated parameter and return types.

## Control flow

```vy
if count > 2 {
    print("large")
} else {
    print("small")
}

for value in range(3) {
    print(value)
}

mut index = 0
while index < 3 {
    index = index + 1
}
```

The language also supports `break` and `continue` inside loops.

## Arrays and built-ins

Array indexing is zero-based. Available array helpers include `len`, `push`, `pop`, `range`, `contains`, `is_empty` and `join`. String helpers include `upper`, `lower`, `trim`, `reverse`, `starts_with`, `ends_with`, `replace` and `split`. Other built-ins include `print`, `str`, `type_of`, `assert`, `abs`, `min` and `max`.

## Structs and enums

```vy
struct Point { x: int, y: int }
enum State { Ready, Running, Stopped }

fn main() {
    mut point = Point(1, 2)
    point.x = 5
    let state = State.Running
    match state {
        State.Ready => { print("ready") }
        State.Running => { print("running") }
        _ => { print("other") }
    }
}
```

Struct fields support primitive annotations. Enum variants currently have no payloads.

## Modules

Use a quoted relative path to import a local source file:

```vy
import "math.vy"
```

Imported declarations are merged into the current program. Namespace aliases and public/private visibility are not implemented.

## Compiler inspection\n\n- `vyron ir file.vy` — print the typed intermediate representation generated from a source file.\n- `vyron ir --check file.vy` — verify that the current AST can be lowered into IR.\n\nThe IR is an internal compiler representation. It is not native machine code, bytecode or a WebAssembly module.\n\n## Compiler inspection\n\n- `vyron ir file.vy` — print the typed intermediate representation.\n- `vyron ir --check file.vy` — validate IR lowering.\n- `vyron ir --optimize file.vy` — print conservatively constant-folded IR.\n- `vyron cfg file.vy` — print the validated basic-block control-flow graph.\n\nThese commands inspect compiler representations; they do not produce native executables or `.wasm` modules.\n\n## CLI

- `vyron run file.vy` — check and execute a source file.
- `vyron check file.vy` — parse imports and run the initial static checks.
- `vyron fmt file.vy` — format a file only when it contains no `//` comments. Until comment-preserving formatting is implemented, files with line comments are rejected without being modified.
- `vyron fmt --check file.vy` — check formatting without writing.
- `vyron repl` — start the interactive interpreter.

The static checker also checks known function and built-in call arity, annotated argument types, selected built-in argument types, unknown function/constructor and variable references, duplicate top-level declarations, and statically known invalid operator operands. It is conservative and incomplete. Runtime checks remain authoritative for expressions it cannot resolve statically.


## Inspecting and optimizing IR

Use `vyron ir program.vy` to print the typed intermediate representation, `vyron ir --check program.vy` to validate lowering, and `vyron ir --optimize program.vy` to inspect the conservative constant-folded IR. Optimization currently operates on the IR representation; program execution still uses the interpreter.
