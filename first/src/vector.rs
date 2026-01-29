
fn main(){
    let mut vv: Vec<i32> = Vec::new();
    vv.push(1);
    vv.push(2);
    vv.push(3);
    println!("{}",vv[0]);
    for i in vv.iter() {
        println!("Vector element: {}", i);
    }
    let  v = vec![1, 2, 3];

    for x in v {
        println!("{}", x);
    }
    // println!("{:?}", v);  ERROR: v moved , owenership transferred to for loop
    let mut v2 = vec![1, 2, 3];
    for x in v2.iter() {
        println!("{}", x);
    }
    for x in &v2 {
        println!("{}", x);
    }
    println!("{:?}", v2); // still works as we only borrowed v
    //both v.iter() and &v are same
    for x in &mut v2 {
        *x += 1;
        println!("{}", x);
    }
    for x in v2.iter_mut() {
        *x += 1;
        println!("{}", x);
    }
    println!("{:?}", v2);
}