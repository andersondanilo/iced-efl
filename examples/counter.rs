use iced_efl::widget::{button, column, container, row, text};
use iced_efl::{Element, Settings};

#[derive(Default)]
struct Counter {
    value: i32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn update(counter: &mut Counter, message: Message) {
    match message {
        Message::Increment => counter.value += 1,
        Message::Decrement => counter.value -= 1,
    }
}

fn view(counter: &Counter) -> Element<'_, Message> {
    container(
        column![
            text(counter.value).size(32),
            row![
                button("-").on_press(Message::Decrement),
                button("+").on_press(Message::Increment),
            ]
            .spacing(8),
        ]
        .spacing(12),
    )
    .padding(24)
    .into()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    iced_efl::run(
        Settings {
            title: String::from("Counter"),
            ..Settings::default()
        },
        Counter::default(),
        update,
        view,
    )
}
