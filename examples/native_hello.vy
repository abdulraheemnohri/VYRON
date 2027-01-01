// Native compiler smoke test: supported integer/boolean subset.
fn add(left: int, right: int) -> int {
    return left + right
}

fn main() {
    let answer: int = add(19, 23)
    print(answer)
    print(answer == 42)
}
