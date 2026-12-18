use iced::{
    Length,
    widget::{Column, Row, button, checkbox, column, row, scrollable, space, text, text_input},
};

// СОХРАНЕНИЯ В ФАЙЛ И ЗАГРУЗКА
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

mod storage;
mod styles;

#[derive(Serialize, Deserialize)]
struct Task {
    title: String,
    done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Filter {
    #[default]
    All,
    Active,
    Completed,
}
#[derive(Default)]
struct TodoApp {
    new_title: String,
    tasks: Vec<Task>,
    filter: Filter,
    storage_path: PathBuf,
    status_error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    TitleInput(String),
    AddTask,
    ToggleTask(usize),
    DeleteTask(usize),
    SetFilter(Filter),
    ClearDoneTask,
}

impl TodoApp {
    fn new() -> Self {
        let storage_path = storage::storage_path();
        eprintln!("tasks.json: {}", storage_path.display());
        let (tasks, status_error) = Self::load_tasks(&storage_path);
        Self {
            tasks,
            storage_path,
            status_error,
            ..Self::default()
        }
    }
    fn update(&mut self, message: Message) {
        let mut changed = false;
        match message {
            Message::TitleInput(value) => {
                self.new_title = value;
            }
            Message::AddTask => {
                let trimmed = self.new_title.trim();
                if !trimmed.is_empty() {
                    self.tasks.push(Task {
                        title: (trimmed).to_string(),
                        done: false,
                    });
                    self.new_title.clear();
                    changed = true;
                }
            }
            Message::ToggleTask(index) => {
                if let Some(task) = self.tasks.get_mut(index) {
                    task.done = !task.done;
                    changed = true;
                }
            }
            Message::DeleteTask(index) => {
                if index < self.tasks.len() {
                    self.tasks.remove(index);
                    changed = true;
                }
            }
            Message::SetFilter(filter) => self.filter = filter,
            Message::ClearDoneTask => {
                let before = self.tasks.len();
                self.tasks.retain(|t| !t.done);
                if self.tasks.len() != before {
                    changed = true;
                }
            }
        }
        if changed {
            self.status_error = Self::save_tasks(&self.storage_path, &self.tasks);
        }
    }
    fn task_row<'a>(&self, index: usize, task: &'a Task) -> Row<'a, Message> {
        row![
            checkbox(task.done).on_toggle(move |_| Message::ToggleTask(index)),
            text(&task.title),
            space::horizontal(),
            button("✕").on_press(Message::DeleteTask(index)),
        ]
        .width(Length::Fill)
        .spacing(8)
        .align_y(iced::Alignment::Center)
    }

    fn view(&self) -> Column<'_, Message> {
        // INPUT
        let input_row = row![
            text_input("Новая задача...", &self.new_title)
                .on_input(Message::TitleInput)
                .on_submit(Message::AddTask),
            button("Добавить").on_press(Message::AddTask),
        ]
        .spacing(8);

        // FILTER
        let filters_row = row![
            button("Все")
                .on_press(Message::SetFilter(Filter::All))
                .style(styles::filter_button(self.filter == Filter::All)),
            button("Активные")
                .on_press(Message::SetFilter(Filter::Active))
                .style(styles::filter_button(self.filter == Filter::Active)),
            button("Готовые")
                .on_press(Message::SetFilter(Filter::Completed))
                .style(styles::filter_button(self.filter == Filter::Completed)),
        ]
        .spacing(8);

        // LIST
        let mut list = column![].spacing(6);
        for (index, task) in self.tasks.iter().enumerate() {
            let matches_filter = match self.filter {
                Filter::All => true,
                Filter::Active => !task.done,
                Filter::Completed => task.done,
            };

            if matches_filter {
                list = list.push(self.task_row(index, task));
            }
        }

        // FOOTER
        let done_count = self.tasks.iter().filter(|t| t.done).count();
        let total_count = self.tasks.len();
        let summary = text(format!("Выполнено: {done_count} / {total_count}"));

        let footer = row![
            summary,
            space::horizontal(),
            button("Очистить выполненные задачи")
                .on_press_maybe((done_count > 0).then_some(Message::ClearDoneTask),)
        ]
        .align_y(iced::Alignment::Center);

        // VIEWPORT
        let mut content = column![
            input_row,
            filters_row,
            scrollable(list).height(Length::Fill).spacing(8),
            footer
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(14)
        .padding(20);

        if let Some(err) = &self.status_error {
            content = content.push(
                text(err)
                    .size(13)
                    .color(iced::Color::from_rgb8(210, 75, 75)),
            );
        }
        content
    }

    fn load_tasks(path: &std::path::Path) -> (Vec<Task>, Option<String>) {
        match storage::load_tasks::<Task>(path) {
            Ok(tasks) => (tasks, None),
            Err(err) => (
                Vec::new(),
                Some(format!("Не удалось загрузить задачи: {err:?}")),
            ),
        }
    }
    fn save_tasks(path: &std::path::Path, tasks: &[Task]) -> Option<String> {
        match storage::save_tasks(path, tasks) {
            Ok(()) => None,
            Err(err) => Some(format!("Не удалось сохранить задачи: {err}")),
        }
    }
}

fn main() -> iced::Result {
    iced::application(TodoApp::new, TodoApp::update, TodoApp::view)
        .title("Мой To-Do")
        .window_size((500.0, 400.0)) // ширина и высота в логических пикселях
        .run()
}
