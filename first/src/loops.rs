fn main(){
    let mut x = 5;
    while x > 0 {
        println!("The value of x is: {}", x);
        x-=1;
    }
    let arr = [(1,2), (3,4), (5,6)];
    //array of tuples so loop through each tuple
    for (a,b) in arr.iter(){
        println!("a: {}, b: {}", a, b);
    }
    for num in 0..5{
        println!("The number is: {}", num);
    }
    for num in 0..=5{
        println!("The inclusive number is: {}", num);
    }
}