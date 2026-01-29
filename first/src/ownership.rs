fn main(){
    let name = "Rustacean".to_string();
    fn take_ownership(s: String) {
        println!("Inside function: {}", s);
    }
    take_ownership(name);
    // println!("After function call: {}", name); // This will cause an error because ownership has moved
    //name's ownership went to s inside the function 

    let t1 = "hello".to_string();
    fn borrow_string(s: &String) {
        // s.push_str(&temp); // This will cause an error because we cannot modify through a reference
        let mut temp = s.clone();
        temp.replace_range(0..1, "1");
        println!("Cloned and modified string: {}", temp);
        println!("Borrowed string: {}", s);
        // s[0] = '3'; // This will cause an error because we cannot modify through a reference
    }
    borrow_string(&t1);
    println!("After borrowing: {}", t1); // This is valid because we only borrowed t1
    
    let mut t2 = "world".to_string();
    fn borrow_string_mut(s: &mut String) {
        let temp = "modified".to_string();
        s.push_str(&temp);
        s.insert(0, 'M');
        println!("Mutably borrowed string: {}", s);
    }
    borrow_string_mut(&mut t2);
    println!("After mutable borrowing: {}", t2); // This is valid because we only mutably borrowed t2
}