use iced::widget::button;
use iced::{Theme, color};

pub fn filter_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let palette = theme.extended_palette();

        let mut style = if active {
            button::primary(theme, status)
        } else {
            button::secondary(theme, status)
        };

        match (active, status) {
            (true, button::Status::Active) => {
                style.background = Some(palette.success.strong.color.into());
                style.text_color = palette.success.strong.text;
            }
            (true, button::Status::Hovered) => {
                style.background = Some(palette.success.base.color.into());
                style.text_color = palette.success.base.text;
            }
            (true, button::Status::Pressed) => {
                style.background = Some(palette.primary.strong.color.into());
                style.text_color = palette.primary.strong.text;
            }

            // Невыбранный фильтр
            (false, button::Status::Hovered) => {
                style.background = Some(palette.background.strong.color.into());
            }
            (false, button::Status::Pressed) => {
                style.background = Some(palette.secondary.strong.color.into());
                style.text_color = palette.secondary.strong.text;
            }
            _ => {}
        }
        style
    }
}

pub fn dangerous_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let palette = theme.extended_palette();

        if active {
            let mut style = button::primary(theme, status);
            style.background = Some(palette.success.strong.color.into());
            style.text_color = color!(255, 255, 255);
            style
        } else {
            button::secondary(theme, status)
        }
    }
}
