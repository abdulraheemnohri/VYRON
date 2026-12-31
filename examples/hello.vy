// VYRON 0.4 — arrays, indexed assignment and built-ins

fn sum(values) {
    mut total = 0
    mut i = 0
    while i < len(values) {
        total = total + values[i]
        i = i + 1
    }
    return total
}

fn main() {
    mut numbers = [10, 20, 30]
    numbers[1] = 25
    push(numbers, 40)

    print("Values: " + numbers)
    print("Sum: " + sum(numbers))
    print("Contains 25: " + contains(numbers, 25))
    print("Type: " + type_of(numbers))
    print("Range: " + range(3))

    print("Removed: " + pop(numbers))
    print("After pop: " + numbers)
}
