fn main(){
    let (x,y,z)= (1,2,"hello");
    //tuple destructuring
    println!("x: {}, y: {}, z: {}", x, y, z);
    const t: i32 = 5;
    println!("t: {}", t);
    let (t1, t2, t3):(i32, i32, &str) = (7,8,"world");
    println!("t1: {}, t2: {}, t3: {}", t1, t2, t3);
    let var1: i32;
    if true {
        var1 = 10;
    }
    else {
        var1 = 20;
    }
    println!("var1 before initialization {}",var1);
}