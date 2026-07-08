// in Rust you can assign a higher order to functions

fn main () {
    let foo: fn(i32, i32) -> i32 = find_area;

    println!("Area is: {}", foo(10, 20));
}

fn find_area(x: i32, y: i32) -> i32 {
    // return sum
    x + y
}
