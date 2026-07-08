fn main() {
    // loops have lables!
    // loop {} starts an infinite loop, can be stopped with break!

    let mut count: i32 = 0;

    'outer: loop {
        let remaining: i32 = 10;

        println!("remaining iterations: {remaining}");

        loop {
            count += 1;

            println!("Count: {count}");

            if count == 10 {
                break 'outer;
            }
        }
    }
}
