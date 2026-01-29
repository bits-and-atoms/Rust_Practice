use std::thread;
use std::time::Duration;

fn main() {
    println!("Main thread started");

    // Store thread handles
    let mut handles = vec![];

    for i in 1..=3 {
        let handle = thread::spawn(move || {
            println!("Thread {} started", i);

            // simulate work
            thread::sleep(Duration::from_secs(1));

            println!("Thread {} finished", i);

            // value returned from thread
            i * 10
        });

        handles.push(handle);
    }

    println!("Main thread waiting for children...");

    // Wait for all threads and collect results
    for handle in handles {
        let result = handle.join().unwrap();
        println!("Got result from thread: {}", result);
    }
    // println!("{}",i);// ERROR: i not found here, ownership moved to thread as move keyword used
    println!("Main thread finished");
}
