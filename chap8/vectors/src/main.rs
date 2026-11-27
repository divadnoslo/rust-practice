fn main() {
    
    // Example 1: Declaring an empty vector
    let v1: Vec<i32> = Vec::new();

    // Example 2: Declare a vector using the macro
    let v2 = vec![1, 2, 3];

    // Example 3:  Updating a vector
    let mut v3 = Vec::new();
    v3.push(5);
    v3.push(6);
    v3.push(7);
    v3.push(8);

    // Example 4: Reading elements of a vector
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // Example 5: Iterating over a immutable vector
    let v5 = vec![100, 32, 57];
    for i in &v5 {
        println!("{i}");
    }

    // Example 6: Iterating and modifying a mutable vector
    let mut v6 = vec![100, 32, 57];
    for i in &mut v6 {
        *i += 50;
    }
    for i in &v6 {
        println!("{i}");
    }

    // Example 7: Storing enums
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

}
