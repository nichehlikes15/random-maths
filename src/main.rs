use std::time::Instant;

use iced::{Alignment, Element, Length, Renderer, Task, Theme};
use iced::{
    futures::TryFutureExt,
    widget::{Row, button, center, column, row, text, text_input},
};
use rand::Rng;
use sqlx::SqlitePool;

mod database;

pub fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

struct App {
    question: String,
    answer: i32,
    input: String,
    answer_text: String,
    correct_answers: i32,
    incorrect_answers: i32,
    user_name: Option<String>,
    timer: Instant,
    pool: Option<SqlitePool>,
}

#[derive(Debug, Clone)]
enum Message {
    ButtonClicked,
    InputChanged(String),
    Saved(Result<(), String>),
    Connected(Result<sqlx::SqlitePool, String>),
}

impl Default for App {
    //startup code
    fn default() -> Self {
        let (q, a) = generate_sum();
        Self {
            question: q,
            answer: a,
            input: String::new(),
            answer_text: String::new(),
            correct_answers: 0i32,
            incorrect_answers: 0i32,
            user_name: None,
            timer: Instant::now(),
            pool: None,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &self.user_name) {
            (Message::ButtonClicked, None) => {
                self.user_name = Some(self.input.clone());
                self.input.clear();
                self.timer = Instant::now();
            }
            (Message::ButtonClicked, Some(_)) => {
                if let Ok(user_answer) = self.input.trim().parse::<i32>() {
                    if user_answer == self.answer {
                        self.answer_text = "Correct!".to_owned();
                        self.correct_answers += 1;
                    } else {
                        self.answer_text = format!("Incorrect! Answer was {}", self.answer);
                        self.incorrect_answers += 1;
                    }
                } else {
                    self.answer_text = "Please enter a valid number".to_owned();
                }

                let (q, a) = generate_sum();
                self.question = q;
                self.answer = a;
                self.input.clear();
            }
            (Message::InputChanged(input), _) => self.input = input,
            (Message::Connected(r), _) => {
                if let Ok(pool) = r {
                    self.pool = Some(pool)
                } else if let Err(e) = r {
                    println!("error: {:?}", e)
                }
            }
            (Message::Saved(r), _) => {
                if r.is_ok() {
                    println!("saved")
                } else if let Err(e) = r {
                    println!("shit hit the fan: {:?}", e)
                }
            }
        };
        if self.correct_answers >= 2
            && let Some(ref pool) = self.pool
            && let Some(ref username) = self.user_name
        {
            self.correct_answers = 0;
            let e = self.timer.elapsed().as_secs_f32();
            dbg!(e);
            self.timer = Instant::now();
            return Task::perform(
                database::insert(username.to_owned(), e, pool.clone()).map_err(|f| f.to_string()),
                Message::Saved,
            );
        }
        if self.pool.is_none() {
            return Task::perform(
                database::pool("sqlite://./sqlite.db").map_err(|f| f.to_string()),
                Message::Connected,
            );
        }
        Task::none()
    }
    fn view(&self) -> Element<'_, Message> {
        let Some(ref user_name) = self.user_name else {
            return center(
                column![
                    text("Enter your username"),
                    text_input("Username", &self.input)
                        .on_input(Message::InputChanged)
                        .on_submit(Message::ButtonClicked)
                        .width(Length::Fixed(150.0)),
                    button("Start") //submit button
                        .padding([10, 20])
                        .on_press(Message::ButtonClicked)
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .padding(20)
            .into();
        };
        let counters: Row<'_, Message, Theme, Renderer> = row![
            text(format!("Correct: {}", self.correct_answers)), //correct answers text
            text("  "),                                         //seperator for text
            text(format!("Incorrect: {}", self.incorrect_answers)), //incorrect answers text
        ]
        .spacing(10);
        center(counters).padding(20);

        let content = column![
            text(user_name),
            text(&self.question), //question text
            text_input("Type your answer...", &self.input) //input field
                .on_input(Message::InputChanged)
                .on_submit(Message::ButtonClicked)
                .width(Length::Fixed(150.0)),
            text(&self.answer_text), //asnwer text (correct/incorrect)
            button("Submit Answer") //submit button
                .padding([10, 20])
                .on_press(Message::ButtonClicked),
        ]
        .spacing(10)
        .align_x(Alignment::Center);
        center(content).padding(20).into()
    }
}

fn generate_sum() -> (String, i32) {
    let mut rng = rand::rng();

    let a = rng.random_range(1..=10);
    let b = rng.random_range(1..=10);

    match rng.random_range(0..3) {
        0 => (format!("{} + {}", a, b), a + b),
        1 => (format!("{} - {}", a, b), a - b),
        _ => (format!("{} × {}", a, b), a * b),
    }
}
