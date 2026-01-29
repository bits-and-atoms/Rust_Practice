use tokio::time::{sleep, Duration};

async fn do_work() {
    println!("Work started!");
    sleep(Duration::from_secs(1)).await;
    println!("Work finished!");
}

#[tokio::main]
async fn main() {
    // ❌ INCORRECT
    // This returns a Future, but we ignore it. 
    // "Work started!" will NEVER print.
    // The Rust compiler will actually give you a warning: "unused implementer of Future"
    do_work(); 

    // ✅ CORRECT
    // This pauses `main`, runs `do_work` to completion, then resumes `main`.
    do_work().await; 
}