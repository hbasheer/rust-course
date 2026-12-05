use std::thread;

fn main() {
    let name = String::from("ana");
    let handle = thread::spawn(|| { // error[E0373]: closure may outlive the current function, but it borrows `name`
        println!("{name}");
    });
    handle.join().unwrap();
}
