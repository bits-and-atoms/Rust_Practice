use std::collections::HashMap;
fn main() {
    let mut scores: HashMap<&str, i32> = HashMap::new();

    // 2️⃣ Insert values
    scores.insert("Alice", 10);
    scores.insert("Bob", 20);
    scores.insert("Carol", 30);

    println!("After insert: {:?}", scores);

    // 3️⃣ Overwrite existing key
    scores.insert("Bob", 25); // Bob already exists → value overwritten

    println!("After overwrite: {:?}", scores);

    // 4️⃣ Remove an existing key
    scores.remove("Alice"); // Alice exists → removed

    // 5️⃣ Try to remove a non-existing key
    scores.remove("David"); // David does NOT exist → nothing happens

    println!("After removals: {:?}", scores);

    // 6️⃣ Iterate mutably: print key and increment value
    for (name, score) in scores.iter_mut() {
        println!("{} => before increment: {}", name, score);
        *score += 1;
    }

    println!("After increment: {:?}", scores);
}
