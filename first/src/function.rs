fn fact(n:i64) -> i64 {
    if n==0 {
        //in rust you dont need to write return statement rather if you just write last expression without semicolon then it will be returned
        return 1;
    }
    fact(n-1)*n
}

fn main(){
    let rel = fact(5);
    println!("Factorial is {}", rel);
}