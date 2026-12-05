use termion::{color, style};

fn main() {
    let ok = format!("{}{}OK{}{}", style::Bold, color::Fg(color::Green), color::Fg(color::Reset), style::Reset);
    let fail = format!("{}FAIL{}", color::Fg(color::Red), color::Fg(color::Reset));
    // printed with {:?} so the escape codes are visible; print them plainly to see colours
    println!("ok:   {ok:?}");
    println!("fail: {fail:?}");
    let (cols, rows) = termion::terminal_size().unwrap_or((80, 24)); // fails without a terminal
    println!("size known: {}", cols > 0 && rows > 0);
}
