mod arrays;
mod tuples;

fn main() {
    println!("Hello, world!");

    borrowing_example();
    borrowing_error_example();
}

fn borrowing_example() {
    let mut s = String::from("hello");

    // Borrow s mutably
    let r1 = &mut s;

    // Modify s through the mutable reference
    r1.push_str(", world");
    r1.push_str("!");

    // Use r1 for the second time
    println!("{}", r1);

    // Mutable borrow ends here, s can be used again
    println!("{}", s);
}

fn borrowing_error_example() {
    // let mut s = String::from("hello");

    // // Borrow s mutably
    // let r1 = &mut s;

    // // Attempt to use s before using r1
    // println!("{}", s); // Error: cannot borrow `s` as immutable because it is also borrowed as mutable

    // // Modify s through the mutable reference
    // r1.push_str(", world");

    // println!("{}", r1);

    // // Mutable borrow ends here, s can be used again
    // println!("{}", s);
}
