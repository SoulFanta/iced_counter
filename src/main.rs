use iced::keyboard::{Key, key::Named};
use iced::{
    Length, Subscription, keyboard,
    widget::{Column, Row, button, checkbox, column, row, scrollable, space, text, text_input},
};
// СОХРАНЕНИЯ В ФАЙЛ И ЗАГРУЗКА
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

mod storage;
mod styles;

const EDIT_INPUT_ID: &str = "edit_task_input";

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    editing: Option<(usize, String)>,
    save_revision: u64,
    is_saving: bool,
}

#[derive(Debug, Clone)]
enum Message {
    TitleInput(String),
    AddTask,
    ToggleTask(usize),
    DeleteTask(usize),

    SetFilter(Filter),
    ClearDoneTask,

    StartEdit(usize),
    EditInput(String),
    CommitEdit,
    CancelEdit,

    TasksLoaded(Result<Vec<Task>, String>),
    TaskSaved {
        revision: u64,
        result: Result<(), String>,
    },
}

impl TodoApp {
    fn new() -> (Self, iced::Task<Message>) {
        let storage_path = storage::storage_path();
        eprintln!("tasks.json: {}", storage_path.display());

        let load_task = iced::Task::perform(
            {
                let path = storage_path.clone();
                async move {
                    storage::load_tasks::<Task>(&path)
                        .map_err(|err| format!("Не удалось загрузить задачи: {err:?}"))
                }
            },
            Message::TasksLoaded,
        );

        let app = Self {
            storage_path,
            ..Self::default()
        };

        (app, load_task)
    }
    fn update(&mut self, message: Message) -> iced::Task<Message> {
        let mut changed = false;
        let mut task_cmd = iced::Task::none();

        match message {
            Message::TitleInput(value) => {
                self.new_title = value;
            }
            Message::AddTask => {
                let trimmed = self.new_title.trim();
                if !trimmed.is_empty() {
                    self.tasks.push(Task {
                        title: trimmed.to_string(),
                        done: false,
                    });
                    self.new_title.clear();
                    changed = true;
                }
            }
            Message::StartEdit(index) => {
                if let Some(task) = self.tasks.get(index) {
                    self.editing = Some((index, task.title.clone()));
                    task_cmd = iced::widget::operation::focus(EDIT_INPUT_ID);
                }
            }
            Message::EditInput(value) => {
                if let Some((_, draft)) = &mut self.editing {
                    *draft = value;
                }
            }
            Message::CommitEdit => {
                if let Some((index, draft)) = self.editing.take() {
                    let trimmed = draft.trim();
                    if !trimmed.is_empty()
                        && let Some(task) = self.tasks.get_mut(index)
                        && task.title != trimmed
                    {
                        task.title = trimmed.to_string();
                        changed = true;
                    }
                }
            }
            Message::CancelEdit => {
                self.editing = None;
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
                    self.editing = match self.editing.take() {
                        Some((edit_idx, _)) if edit_idx == index => None,
                        Some((edit_idx, draft)) if edit_idx > index => Some((edit_idx - 1, draft)),
                        other => other,
                    };
                    changed = true;
                }
            }
            Message::SetFilter(filter) => {
                self.filter = filter;
                self.editing = None;
            }
            Message::ClearDoneTask => {
                let before = self.tasks.len();
                self.tasks.retain(|t| !t.done);
                if self.tasks.len() != before {
                    changed = true;
                    self.editing = None;
                }
            }
            Message::TasksLoaded(result) => match result {
                Ok(tasks) => {
                    self.tasks = tasks;
                    self.status_error = None;
                }
                Err(err) => {
                    self.tasks.clear();
                    self.status_error = Some(err);
                }
            },
            Message::TaskSaved { revision, result } => {
                if revision == self.save_revision {
                    self.is_saving = false;
                    self.status_error = result.err();
                }
            }
        }

        if changed {
            self.save_revision += 1;
            let revision = self.save_revision;
            self.is_saving = true;

            let path = self.storage_path.clone();
            let snapshot = self.tasks.clone();

            let save_task = iced::Task::perform(
                async move { Self::save_tasks_async(path, snapshot) },
                move |result| Message::TaskSaved { revision, result },
            );

            task_cmd = iced::Task::batch([task_cmd, save_task]);
        }
        task_cmd
    }
    fn task_row<'a>(&self, index: usize, task: &'a Task) -> Row<'a, Message> {
        if let Some((edit_idx, draft)) = &self.editing
            && *edit_idx == index
        {
            return row![
                text_input("Название задачи...", draft)
                    .id(EDIT_INPUT_ID)
                    .on_input(Message::EditInput)
                    .on_submit(Message::CommitEdit)
                    .width(Length::Fill),
                button("✓").on_press(Message::CommitEdit),
                button("✕").on_press(Message::CancelEdit),
            ]
            .width(Length::Fill)
            .spacing(8)
            .align_y(iced::Alignment::Center);
        }

        row![
            checkbox(task.done).on_toggle(move |_| Message::ToggleTask(index)),
            text(&task.title),
            space::horizontal(),
            button("✎").on_press(Message::StartEdit(index)),
            button("✕").on_press(Message::DeleteTask(index)),
        ]
        .width(Length::Fill)
        .spacing(8)
        .align_y(iced::Alignment::Center)
    }

    fn subscription(&self) -> Subscription<Message> {
        // EDITING EVENT
        if self.editing.is_none() {
            return Subscription::none();
        }
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            } => Some(Message::CancelEdit),
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                ..
            } => Some(Message::CommitEdit),
            _ => None,
        })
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
    fn save_tasks_async(path: PathBuf, tasks: Vec<Task>) -> Result<(), String> {
        storage::save_tasks(&path, &tasks)
            .map_err(|err| format!("Не удалось сохранить задачи: {err}"))
    }
}

fn main() -> iced::Result {
    iced::application(TodoApp::new, TodoApp::update, TodoApp::view)
        .subscription(TodoApp::subscription)
        .title("Мой To-Do")
        .window_size((500.0, 400.0)) // ширина и высота в логических пикселях
        .run()
}
