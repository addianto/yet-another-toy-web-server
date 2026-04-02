use std::thread;
use std::time::Duration;

fn main() {
    example_1();
    example_2();
}

fn example_1() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("Hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(100));
        }
    });

    for i in 1..5 {
        println!("Hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(100));
    }

    handle.join().unwrap();
}

fn example_2() {
    let v = vec![1, 2, 3];

    // Compile error. The closure may outlive the current function that owns the ownership of v.
    // Why it is a problem?
    // Imagine two scenarios if we are not using Rust:
    // 1. The spawned thread runs instantly and finishes before the main thread that executes example_2.
    //    In this case, v is still present and can be read by the spawned thread.
    // 2. The spawned thread runs after the main thread finishes. This is possible due to the scheduling done by the OS.
    //    In this case, v is dropped from the heap. Hence, the spawned thread is unable to read `v`, resulting in null pointer exception (if we are using a Java-like language) or undefined behaviour in Rust.
    // Rust prevents this problem in compile time.
    let handle = thread::spawn(|| {
        println!("Here is a vector: {:?}", v);
    });

    handle.join().unwrap();
}
