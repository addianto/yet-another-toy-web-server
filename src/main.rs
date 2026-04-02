use std::thread;
use std::sync::{Arc,mpsc};
use std::time::Duration;

fn main() {
    example_1();
    example_2();
    example_2_two_threads();
    example_3();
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

    // This fixes the previous compile error.
    // Previously, `v` is a vector (Vec) on example_2's stack frame that owns data stored in the heap.
    // By using `move`, we transfer the ownership of `v` into the closure, and then the closure is moved into the spawned thread.
    let handle = thread::spawn(move || {
        println!("Here is a vector: {:?}", v);
    });

    handle.join().unwrap();
}


fn example_2_two_threads() {
    // `message` is an Arc that points to a String buffer containing "Hello, Rust"

    // The visualisation can be imagined as follows:
    // | stack frame |               | heap |
    // |-------------|               |------|
    // | message     | - - - - - ->  | Arc -> (1, "Hello, Rust")
    let message = Arc::new(String::from("Hello, Rust"));

    // The visualisation:
    // | stack frame |               | heap |
    // |-------------|               |------|
    // | message     | - - - - - ->  | Arc -> (2, "Hello, Rust")
    //                                 ^
    // | first_message | - - - - - - - |
    let first_message = Arc::clone(&message);
    let first_thread_handle = thread::spawn(move || {
        println!("First thread: {}", first_message);
    });


    // The visualisation:
    // | stack frame |               | heap |
    // |-------------|               |------|
    // | message     | - - - - - ->  | Arc -> (3, "Hello, Rust") // assuming the first thread hasn't finished yet
    //                                 ^
    // | first_message | - - - - - - - |
    //                                 ^
    // | second_message | - - - - - -  |
    let second_message = message.clone(); // Same as Arc::clone.
    let second_thread_handle = thread::spawn(move || {
        println!("Second thread: {}", second_message);
    });

    first_thread_handle.join().unwrap();
    second_thread_handle.join().unwrap();
}

fn example_3() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("Hello 123");
        tx.send(val).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Got: {}", received);
}
