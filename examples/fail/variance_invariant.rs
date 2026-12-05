fn overwrite<'a>(slot: &mut &'a str, value: &'a str) {
    *slot = value;
}

fn main() {
    let mut keep: &'static str = "static";
    {
        let temp = String::from("temp");
        overwrite(&mut keep, &temp); // error[E0597]: `temp` does not live long enough
    }
    println!("{keep}");
}
