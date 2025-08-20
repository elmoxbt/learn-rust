fn main() {
    println!("Running functions example!");
    
    // Call some example functions
    greet("Rust");
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
    
    let area = calculate_area(4.0, 6.0);
    println!("Area of rectangle: {}", area);
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn calculate_area(width: f64, height: f64) -> f64 {
    width * height
}
