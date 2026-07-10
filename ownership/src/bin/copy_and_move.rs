fn main () {

    let x: i32 = 5;
    let y: i32 = x;     // copy

    let s1: String = String::from("Hello");
    let s2: String = s1;    // Move (not copy)

    println!("string is: {s1}");

    /*
        printing s1 instead of s2 gives the following error

        6 |     let s1: String = String::from("Hello");
          |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
        7 |     let s2: String = s1;    // Move (not copy)
          |                      -- value moved here
        8 |
        9 |     println!("string is: {s1}");
          |                           ^^ value borrowed here after move

        so basically, s1 is MOVED to s2, so now s1 doesnt exists. s2 is the new owner

        -> int are stored directly on the stack, so they're cheaper
           Strings are stored in the heap (heap only has the pointer to it)

        if needed we can use the .clone() method to clone
    */
}
