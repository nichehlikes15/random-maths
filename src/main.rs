use iced::widget::{Row, button, center, column, row, text, text_input};
use iced::{Alignment, Element, Length, Renderer, Task, Theme};
use rand::Rng;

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
}

#[derive(Debug, Clone)]
enum Message {
    ButtonClicked,
    InputChanged(String),
}

impl Default for App { //startup code
    fn default() -> Self {
        let (q, a) = generate_sum();
        Self {
            question: q,
            answer: a,
            input: String::new(),
            answer_text: String::new(),
            correct_answers: 0i32,
            incorrect_answers: 0i32
        }
    }
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ButtonClicked => {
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
                Task::none()
            }
            Message::InputChanged(value) => {
                self.input = value;
                Task::none()
            }
        }
    }
    fn view(&self) -> Element<'_, Message> {
        let counters: Row<'_, Message, Theme, Renderer> = row![
            text(format!("Correct: {}", self.correct_answers)), //correct answers text
            text("  "), //seperator for text 
            text(format!("Incorrect: {}", self.incorrect_answers)), //incorrect answers text
        ]
        .spacing(10);
        center(counters).padding(20);

        let content = column![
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