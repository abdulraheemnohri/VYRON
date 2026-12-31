// VYRON 0.3 — functions, arrays, indexing and loops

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
    push(numbers, 40)

    print("Values: " + numbers)
    print("Sum: " + sum(numbers))
    print("Last: " + pop(numbers))
    print("After pop: " + numbers)

    if len(numbers) == 3 {
        print("Array operations successful")
    } else {
        print("Unexpected array length")
    }
}
