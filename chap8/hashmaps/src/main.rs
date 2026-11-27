fn main() {
    
    use std::collections::HashMap;

    // Create a Hasp Map
    let mut scores = HashMap::new();

    // Insert kays and values
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // Access a value via a key
    let team_name = String::from("Blue");
    let _score = scores.get(&team_name).copied().unwrap_or(0);

    // Iterate over keys and values
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Overwrite a value whether it exists or not
    scores.insert(String::from("Blue"), 25);
    println!("{scores:?}");

    // Add a key and value only if the key is not present
    scores.entry(String::from("Blue")).or_insert(50);
    println!("{scores:?}");

    // Update a key value based on its old value
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map:?}");

}
