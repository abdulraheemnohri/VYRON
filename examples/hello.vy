// VYRON 0.2 — functions, variables, conditions and loops

fn greet(name) {
    print("Hello, " + name)
}

fn factorial(n) {
    mut result = 1
    mut i = 1
    while i <= n {
        result = result * i
        i = i + 1
    }
    return result
}

fn main() {
    greet("VYRON")
    let answer = factorial(5)
    print("5! = " + answer)

    if answer == 120 {
        print("All systems operational")
    } else {
        print("Unexpected result")
    }
}
