use std::thread;
use std::time::Duration;

fn main() {
    example_1();
    example_2();
    example_2_two_threads();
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
    let message = String::from("Hello, Rust");

    let first_thread_handle = thread::spawn(move || {
        println!("First thread: {}", message);
    });

    // Another compile error!
    // The ownership of the data (i.e., `message`) has been transferred to the closure in the first thread and cannot be moved again.
    // Imagine the data has been taken by the first thread. So the second thread is unable to get the data because it has been consumed.
    let second_thread_handle = thread::spawn(move || {
        println!("Second thread: {}", message);
    });

    first_thread_handle.join().unwrap();
    second_thread_handle.join().unwrap();
}
