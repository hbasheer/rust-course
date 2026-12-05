use iced::widget::{Column, button, column, text};

pub fn main() -> iced::Result {
    iced::run(update, view) // the state type here is u64, starting at its default 0
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn update(value: &mut u64, message: Message) {
    match message {
        Message::Increment => *value += 1,
        Message::Decrement => *value = value.saturating_sub(1),
    }
}

fn view(value: &u64) -> Column<'_, Message> {
    column![
        button("+").on_press(Message::Increment),
        text(value).size(50),
        button("-").on_press(Message::Decrement),
    ]
}
