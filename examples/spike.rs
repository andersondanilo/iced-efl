use enkindle::loop_::{self, Timer};
use enkindle::widget::Win;
use enkindle::{Class, Construction, Efl, Position, Size};

fn main() {
    let efl = Efl::init().expect("efl");
    efl.quit_on_last_window_closed();

    let win = Win::builder().title("spike").autodel(true).build().unwrap();
    win.set_size(Size::new(400, 300));

    let button = win
        .create_child(Class::Button, Construction::new().text("Hello"))
        .unwrap();
    let text = win
        .create_child(Class::Textblock, Construction::new())
        .unwrap();
    println!("before show: button min={:?} size={:?}", button.hint_size_combined_min(), button.size());
    button.set_position(Position { x: 50, y: 60 });
    button.set_size(Size::new(120, 40));
    button.set_visible(true);
    text.set_position(Position { x: 50, y: 150 });
    text.set_size(Size::new(200, 30));
    text.set_visible(true);
    win.set_visible(true);

    let _t = Timer::once(1.0, move |_| {
        println!("after show: button min={:?} geometry={:?}", button.hint_size_combined_min(), button.geometry());
        println!("text min={:?} geometry={:?}", text.hint_size_combined_min(), text.geometry());
        loop_::quit(0);
    })
    .unwrap();
    loop_::run();
}
