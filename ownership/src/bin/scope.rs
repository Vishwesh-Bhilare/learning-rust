fn main () {

    // Rule 3: when owner goes out of scope, value will be dropped

    {   // creating a new scope
        let s: &str = "hey";

        println!("{s}");
    }   // ending scope, so s is dropped

    // println!("{s}");     // results in an error because there is no more 's'

}
