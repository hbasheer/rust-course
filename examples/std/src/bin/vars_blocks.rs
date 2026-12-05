fn main() {
    let tier = {
        let points = 120;
        if points > 100 { "gold" } else { "silver" } // the last expression is the value
    };

    let x = 1;
    {
        let x = x * 10; // shadows only inside this block
        println!("inner x = {x}");
    }
    println!("outer x = {x}, tier = {tier}");
}
