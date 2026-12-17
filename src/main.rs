use iced::Color;
use iced::widget::{Column, button, column, text, text_input};

#[derive(Default)]
struct Converter {
    input_c: String,
    output_f: String,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
    Convert,
}

impl Converter {
    fn update(&mut self, message: Message) {
        match message {
            Message::InputChanged(value) => {
                self.input_c = value;
                self.error = None;
            }
            Message::Convert => {
                if self.input_c.trim().is_empty() {
                    self.error = Some("input_c не может быть пустым".to_string());
                    return;
                }
                match self.input_c.trim().replace(',', ".").parse::<f64>() {
                    Ok(c) => {
                        self.error = None;
                        let f = c * 1.8 + 32.0;
                        self.output_f = format!("{:.2}", f);
                    }
                    Err(_) => {
                        self.error = Some("Введите корректное число".to_string());
                    }
                }
            }
        }
    }

    fn view(&self) -> Column<'_, Message> {
        let mut content = column![
            text_input("Введите градусы", &self.input_c)
                .on_input(Message::InputChanged)
                .on_submit(Message::Convert),
            button("Конвертировать").on_press(Message::Convert),
        ]
        .spacing(12)
        .padding(20);

        if !self.output_f.is_empty() {
            content = content.push(text(format!("Результат: {} °F", self.output_f)));
        }

        if let Some(err) = &self.error {
            content = content.push(text(err).color(Color::from_rgb8(230, 57, 70)));
        }

        content
    }
}

fn main() -> iced::Result {
    iced::run(Converter::update, Converter::view)
}
