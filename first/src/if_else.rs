fn main(){
    let x = if 7>4{
        10
    } else {
        20
    };
    // this ; is important as it make sure x gets the value from the if expression
    println!("The value of x is: {}", x);
}