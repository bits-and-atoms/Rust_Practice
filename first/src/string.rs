fn main(){
    let name = "Rustacean";
    println!("Hello, {}!", name);
    //name is a &str type which has pointer, length
    // name = "NewName"; // This will cause an error because &str is immutable
    let mut greet = "hello".to_string(); // Convert &str to String
    println!("Greet: {}", greet);
    //String is mutable but use mut and has pointer,length,capacity
    greet = "hi".to_string(); // This is valid
    println!("Greet: {}", greet);
    let temp = name;
    println!("Temp: {}", temp);
    // println!("Name: {}", name); // This is valid because &str implements Copy trait
    temp = greet;
    println!("Temp after reassignment: {}", temp);
    // println!("Greet after move: {}", greet); // This will cause an error because String does not implement Copy trait
    //greet is now deleted now only temp has the ownership of the String
}