// VYRON 0.8 — structs, typed bindings, arrays and control flow

struct Point { x: int, y: int }\n\nfn sum(values: array) -> int {
    mut total: int = 0
    mut i = 0
    while i < len(values) {
        total = total + values[i]
        i = i + 1
    }
    return total
}

fn describe(value: int) -> string {
    return "value = " + value
}

fn main() {
    let origin = Point(0, 0)\n    print("Origin x: " + origin.x)\n\n    mut numbers: array = [10, 20, 30]
    numbers[1] = 25
    push(numbers, 40)

    let language: string = "VYRON"
    let stable: bool = true
    print("Language: " + language)
    print(describe(42))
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

    print("Removed: " + pop(numbers))
    print("After pop: " + numbers)
}
