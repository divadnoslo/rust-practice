fn main() {
    
    // Example 1: Creating a string
    let mut _s1 = String::new();

    // Example 2: String literal to String
    let data = "initial comments";

    let _s2 = data.to_string();
    // or, let s2 = "initial comments".to_string();
    // or, let s2 = String::from("initial comments");

    // Example 3: Updating a string with a string literal
    let mut s3 = String::from("foo");
    s3.push_str(" bar");
    println!("{s3}");

    // Example 4: Updating a string with another string
    let mut s4 = String::from("foo");
    let another_s = " bar";
    s4.push_str(another_s);
    println!("{s4}");

    // Example 5: Concatinate a vector with +
    let sa = String::from("Hello, ");
    let sb = String::from("world!");
    let sc = sa + &sb; // note sa has been moved here and can no longer be used
    println!("{sc}");

    // Example 6: Concatinate a vector with the format! macro
    let sd = String::from("tic");
    let se = String::from("tac");
    let sf = String::from("toe");
    let sg = format!("{sd}-{se}-{sf}");
    println!("{sg}");

    // Example 7: Iterating over strings
    for c in "Зд".chars() {
        println!("{c}");
    }

}
