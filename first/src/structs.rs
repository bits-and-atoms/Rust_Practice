struct User {
    name: String,
    age: u32,
    active: bool,
}
impl User {
    // Associated function (like a constructor)
    fn new(name: &str, age: u32) -> User {
        User {
            name: name.to_string(),
            age,
            active: true,
        }
    }

    // Method that reads data (borrows immutably)
    fn greet(&self) {
        println!(
            "Hi, my name is {} and I am {} years old.",
            self.name, self.age
        );
    }

    // Method that modifies data (mutable borrow)
    fn birthday(&mut self) {
        self.age += 1;
    }

    // Method that returns data
    fn is_active(&self) -> bool {
        self.active
    }
}
fn main() {
    // Create an instance
    let mut user1 = User::new("Subham", 25);
    let user2 = User::new("Alice", 30);
    // user2.birthday(); // This will cause an error because user2 is not mutable 
    // Access data members
    println!("Name: {}", user1.name);
    println!("Age: {}", user1.age);
    println!("Active: {}", user1.active);

    // Call methods
    user1.greet();

    user1.birthday();
    println!("Age after birthday: {}", user1.age);

    println!("Is active? {}", user1.is_active());
}

