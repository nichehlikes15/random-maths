use std::time::Instant;
use iced::{
    Alignment, Element, Length, futures::TryFutureExt, task::Task, widget::{button, center, column, container, row, stack, text, text_input}
};
use rand::Rng;
use sqlx::SqlitePool;
use bcrypt::{hash, DEFAULT_COST};
use keybinds::{Keybinds, KeyInput, Key, Mods};

mod database;

pub fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

struct App {
    error: String,
    question: String,
    answer: i32,

    username_input: String,
    password_input: String,
    answer_text: String,

    answer_input: String,

    correct_answers: i32,
    incorrect_answers: i32,
    user_name: Option<String>,
    password: Option<String>,
    timer: Instant,
    pool: Option<SqlitePool>,
}

#[derive(Debug, Clone)]
enum Message {
    UsernameChanged(String),
    PasswordChanged(String),
    Login,
    Signup,

    AnswerChanged(String),

    ButtonClicked,
    Saved(Result<(), String>),
    Checked(Result<bool, String>),
    Connected(Result<sqlx::SqlitePool, String>),
}

impl Default for App {
    //startup code
    fn default() -> Self {
        let (q, a) = generate_sum();
        Self {
            error: String::new(),
            question: q,
            answer: a,

            username_input: String::new(),
            password_input: String::new(),
            answer_text: String::new(),

            answer_input: String::new(),
            
            correct_answers: 0i32,
            incorrect_answers: 0i32,
            password: None,
            user_name: None,
            timer: Instant::now(),
            pool: None,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            //LOGIN PAGE
            Message::UsernameChanged(input) => self.username_input = input,
            Message::PasswordChanged(input) => self.password_input = input,
            Message::Login => {
                if !self.username_input.trim().is_empty() && !self.password_input.trim().is_empty() {
                    if let Some(pool) = self.pool.clone() {
                        let username = self.username_input.clone();
                        let password = self.password_input.clone();

                        return Task::perform(
                            async move {
                                database::check(username, password, &pool)
                                    .await
                                    .map_err(|e| e.to_string())
                            },
                            Message::Checked,
                        );
                    } else {
                        println!("Shit hit the fan 2.0.1")
                    }
                    
                    if self.pool.is_none() {
                        return Task::perform(
                            database::pool("sqlite://./sqlite.db").map_err(|f| f.to_string()),
                            Message::Connected,
                        );
                    }

                    return Task::none()
                } else {
                    println!("You must submit both a username and a password!")
                }
            }
            Message::Signup => {
                if !self.username_input.trim().is_empty() && !self.password_input.trim().is_empty() {
                    let password_hash = match hash(&self.password_input, DEFAULT_COST) {
                        Ok(h) => h,
                        Err(e) => {
                            println!("Error hashing password: {:?}", e);
                            return Task::none();
                        }
                    };
                    println!("{}", password_hash);
                    self.user_name = Some(self.username_input.clone());
                    self.password = Some(password_hash.clone());

                    if let Some(ref pool) = self.pool {
                        if let Some(ref username) = self.user_name {
                            return Task::perform(
                                database::insert(username.to_owned(), password_hash, 0.0, pool.clone()).map_err(|f| f.to_string()),
                                Message::Saved,
                            );
                        } else {
                            println!("Shit hit the fan 3.0");
                        }

                    } else {
                        println!("Shit hit the fan 2.0")
                    }
                    
                    if self.pool.is_none() {
                        return Task::perform(
                            database::pool("sqlite://./sqlite.db").map_err(|f| f.to_string()),
                            Message::Connected,
                        );
                    }
                    
                    self.user_name = Some(self.username_input.clone());
                    self.username_input.clear();
                    self.timer = Instant::now();
                    println!("timer started");

                    return Task::none()
                } else {
                    println!("You must submit both a username and a password!");
                    return Task::none()
                };
            },

            Message::AnswerChanged(input) => self.answer_input = input,

            Message::ButtonClicked => {
                if let Ok(user_answer) = self.answer_input.trim().parse::<i32>() {
                    if user_answer == self.answer {
                        self.answer_text = "Correct!".to_owned();
                        self.correct_answers += 1;
                        println!("{}", self.correct_answers)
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
                self.answer_input.clear();
            }
            
            Message::Saved(r) => {
                if r.is_ok() {
                    println!("saved")
                } else if let Err(e) = r {
                    println!("shit hit the fan saved: {:?}", e)
                }
            },
            Message::Checked(r) => {
                match r {
                    Ok(true) => {
                        println!("Login successful");
                        self.user_name = Some(self.username_input.clone());
                        self.username_input.clear();
                        self.timer = Instant::now();
                        println!("timer started");
                    }

                    Ok(false) => {
                        println!("Invalid username or password");
                        self.error = "Invaild username or password".to_owned();
                        self.user_name = None;
                    }

                    Err(e) => {
                        println!("shit hit the fan checked: {:?}", e);
                        self.user_name = None;
                    }
                }
            }
            Message::Connected(r) => {
                if let Ok(pool) = r {
                    self.pool = Some(pool)
                } else if let Err(e) = r {
                    println!("shit hit the fan connected: {:?}", e)
                }
            }
        };
        if self.correct_answers >= 10
            && let Some(pool) = self.pool.clone()
            && let Some(username) = self.user_name.clone()
            && let Some(password) = self.password.clone()
        {
            println!("2 answered");
            self.correct_answers = 0;
            let e = self.timer.elapsed().as_secs_f32();
            dbg!(e);
            self.timer = Instant::now();
            return Task::perform(
                database::update(username, password, e, pool.clone()).map_err(|f| f.to_string()),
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

        //LOGIN PAGE

        let Some(ref user_name) = self.user_name else {
            return center(
                column![
                    // Title
                    text("Login").size(32),

                    // Error
                    container(text(&self.error)),

                    // Username
                    column![
                        text("Username:").size(14),
                        text_input("Username", &self.username_input)
                            .on_input(Message::UsernameChanged)
                            //.on_submit(Message::ButtonClicked)
                            .width(Length::Fixed(200.0)),
                    ]
                    .align_x(Alignment::Start),

                    // Password
                    column![
                        text("Password:").size(14),
                        text_input("Password", &self.password_input)
                            .on_input(Message::PasswordChanged)
                            //.on_submit(Message::ButtonClicked)
                            .width(Length::Fixed(200.0))
                            .secure(true),
                    ]
                    .align_x(Alignment::Start),

                    // Buttons row
                    row![
                        button("Login")
                            .padding([6, 14])
                            .on_press(Message::Login),

                        button("Signup")
                            .padding([6, 14])
                            .on_press(Message::Signup),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                ]
                .spacing(15)
                .align_x(Alignment::Center),
            )
            .padding(20)
            .into();
        };

        //STATS
        let stats = container(
            column![
                text(format!("Correct: {}", self.correct_answers)),
                text(format!("Incorrect: {}", self.incorrect_answers)),
            ]
            .spacing(4)
            .align_x(Alignment::Start),
        )
        .padding(12)
        .align_x(Alignment::Start)
        .align_y(Alignment::Start);

        //MAIN QUESTION PAGE

        let content = column![
            //Username Display
            text(user_name),

            //Question Text
            text(&self.question),

            //Answer Field
            text_input("Type your answer...", &self.answer_input)
                .on_input(Message::AnswerChanged)
                //.on_submit(Message::ButtonClicked)
                .width(Length::Fixed(150.0)),
            
            //Answer Text
            text(&self.answer_text),

            //Submit Button
            button("Submit Answer")
                .padding([10, 20])
                .on_press(Message::ButtonClicked),
                .
        ]
        .spacing(10)
        .align_x(Alignment::Center);
        stack![
            center(content).padding(20),
            stats,
        ]
        .into()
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