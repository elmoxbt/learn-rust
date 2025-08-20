fn sub(a: i32, b: i32) -> i32 {
    a - b
}

fn main() {
    let a = 5;
    let b = 10;
    let sum = a + b;
    let difference = a - b;
    let product = a * b;
    let quotient = a / b;
    let remainder = a % b;
    println!("The sum of {} and {} is {}", a, b, sum);
    println!("The difference of {} and {} is {}", a, b, difference);
    println!("The product of {} and {} is {}", a, b, product);
    println!("The quotient of {} and {} is {}", a, b, quotient);
    println!("The remainder of {} and {} is {}", a, b, remainder);
    let rem = sub(a, b);
    println!("The difference of {} and {} using sub function is {}", a, b, rem);
}