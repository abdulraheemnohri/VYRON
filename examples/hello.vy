// VYRON 0.12 — structs, enums, pattern matching and typed functions

import "math.vy"

struct Point { x: int, y: int }
enum State { Ready, Running, Stopped }

fn sum(values: array) -> int {
    mut total: int = 0
    for value in values {
        total = total + value
    }
    return total
}

fn describe(value: int) -> string {
    return "value = " + value
}

fn main() {
    let origin = Point(0, 0)
    print("Origin x: " + origin.x)
    assert(origin.x == 0, "origin must start at zero")
    print("Absolute value: " + abs(-12))
    print("Minimum: " + min(8, 3))
    print("Maximum: " + max(8, 3))
    print("Uppercase: " + upper("vyron"))
    print("Trimmed: " + trim("  language  "))
    print("Joined: " + join(split("one,two,three", ","), " | "))
    print("Reversed: " + reverse("VYRON"))

    let state = State.Running
    match state {
        State.Ready => { print("Ready") }
        State.Running => { print("Running") }
        _ => { print("Stopped") }
    }

    mut numbers: array = [10, 20, 30]
    numbers[1] = 25
    push(numbers, 40)

    let language: string = "VYRON"
    let stable: bool = true
    print("Language: " + language)
    print(describe(42))
    print("Square 5: " + square(5))
    print("Typed bindings: " + stable)
    print("Values: " + numbers)
    print("Sum: " + sum(numbers))
    print("Contains 25: " + contains(numbers, 25))
    print("Type: " + type_of(numbers))
    print("Range: " + range(3))

    print("Even values:")
    for value in numbers {
        if value % 2 == 0 { print(value) }
    }

    origin.x = 7
    print("Updated origin x: " + origin.x)
    print("Removed: " + pop(numbers))
    print("After pop: " + numbers)
}
