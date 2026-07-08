// functions which return value
fn main() {
    println!("Hello der");

    println!("Area is: {}", find_area(10,20));
}

// '->' is used to show return data type
fn find_area(x: i32, y: i32) -> i32 {
    // notice how the last/returning value dont have semicolon at the end
    x * y
}
