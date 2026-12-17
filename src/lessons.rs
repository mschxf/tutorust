//! All course content. Each lesson has instructions, starter code, hidden-until-run tests,
//! hints and a reference solution. Add a lesson by pushing another `Lesson` into `all()`.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Egui,
    Net,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Egui => "egui",
            Group::Net => "net",
        }
    }

    pub fn manifest(self) -> &'static str {
        match self {
            Group::Egui => {
                "[package]\nname = \"course_ws_egui\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\negui = \"0.34\"\n"
            }
            Group::Net => {
                "[package]\nname = \"course_ws_net\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde = { version = \"1\", features = [\"derive\"] }\nserde_json = \"1\"\nreqwest = { version = \"0.12\", default-features = false, features = [\"blocking\", \"json\", \"rustls-tls\"] }\n"
            }
        }
    }

    /// Helper code available to the tests of this group.
    pub fn prelude(self) -> &'static str {
        match self {
            Group::Egui => EGUI_HARNESS,
            Group::Net => "",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Plain `rustc --test`, no dependencies.
    Std,
    /// Cargo workspace with crates.
    Cargo(Group),
}

#[derive(Clone)]
pub struct Lesson {
    pub id: &'static str,
    pub stage: &'static str,
    pub title: &'static str,
    pub mode: Mode,
    pub text: &'static str,
    pub starter: &'static str,
    pub tests: &'static str,
    pub solution: &'static str,
    pub hints: &'static [&'static str],
}

/// Renders egui code headlessly and returns every piece of text it drew.
const EGUI_HARNESS: &str = r####"
    fn render(mut add: impl FnMut(&mut egui::Ui)) -> String {
        let ctx = egui::Context::default();
        let mut text = String::new();
        for _ in 0..2 {
            let out = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| add(ui));
            });
            text.clear();
            for clipped in &out.shapes {
                collect_text(&clipped.shape, &mut text);
            }
        }
        text
    }

    fn collect_text(shape: &egui::epaint::Shape, out: &mut String) {
        match shape {
            egui::epaint::Shape::Text(t) => {
                out.push_str(&t.galley.job.text);
                out.push('\n');
            }
            egui::epaint::Shape::Vec(v) => {
                for s in v {
                    collect_text(s, out);
                }
            }
            _ => {}
        }
    }
"####;

const S1: &str = "Stage 1 - Core Rust";
const S2: &str = "Stage 2 - egui";
const S3: &str = "Stage 3 - Crates";

pub fn all() -> Vec<Lesson> {
    vec![
        // ------------------------------------------------------------------ Stage 1
        Lesson {
            id: "s1-functions",
            stage: S1,
            title: "1. Functions & control flow",
            mode: Mode::Std,
            text: r####"# Goal
Replace each todo!() so the tests pass. Press Check (Ctrl+Enter) any time.

# Concepts
- Variables are immutable by default: let x = 1; let mut y = 2;
- Types are explicit and never convert silently: use `as` (for example n as f64).
- if and match are expressions that produce a value.
- The last expression in a function (no semicolon) is its return value.

# Example
```
fn describe(n: i32) -> &'static str {
    if n < 0 { "negative" } else { "not negative" }
}
```

# Your task
Implement fizzbuzz and c_to_f in the editor. Start typing a name and watch the autocomplete popup; press Tab to accept."####,
            starter: r####"/// "Fizz" for multiples of 3, "Buzz" for multiples of 5,
/// "FizzBuzz" for both, otherwise the number as text.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// Convert Celsius to Fahrenheit.
pub fn c_to_f(c: f64) -> f64 {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l1_fizzbuzz() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }
    #[test]
    fn l1_temperature() {
        assert!((c_to_f(100.0) - 212.0).abs() < 1e-9);
        assert!((c_to_f(-40.0) + 40.0).abs() < 1e-9);
    }
"####,
            solution: r####"pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

pub fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}
"####,
            hints: &[
                "match on the tuple (n % 3, n % 5) and use _ for 'anything'.",
                "n.to_string() turns a number into a String.",
                "Fahrenheit = Celsius * 9 / 5 + 32. Remember float literals need a decimal point: 9.0",
            ],
        },
        Lesson {
            id: "s1-ownership",
            stage: S1,
            title: "2. Ownership & borrowing",
            mode: Mode::Std,
            text: r####"# Concepts
- Every value has exactly one owner. Passing a String by value MOVES it.
- &T borrows read-only; &mut T borrows exclusively and may modify.
- &str is a borrowed view of text, so functions that only read text should take &str.
- A function returning a reference (like first_word) returns a view INTO its input.

# Your task
Implement first_word (borrow), push_twice (mutable borrow) and shout (takes ownership)."####,
            starter: r####"/// The text before the first space ("" for empty input).
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// Push `x` onto the vector two times.
pub fn push_twice(v: &mut Vec<i32>, x: i32) {
    todo!()
}

/// Takes ownership of the String and returns it uppercase with a "!" at the end.
pub fn shout(s: String) -> String {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l2_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("one"), "one");
        assert_eq!(first_word(""), "");
    }
    #[test]
    fn l2_push_twice() {
        let mut v = vec![1];
        push_twice(&mut v, 9);
        assert_eq!(v, vec![1, 9, 9]);
    }
    #[test]
    fn l2_shout() {
        assert_eq!(shout("hi".to_string()), "HI!");
    }
"####,
            solution: r####"pub fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

pub fn push_twice(v: &mut Vec<i32>, x: i32) {
    v.push(x);
    v.push(x);
}

pub fn shout(s: String) -> String {
    format!("{}!", s.to_uppercase())
}
"####,
            hints: &[
                "s.split(' ') is an iterator; .next() gives an Option<&str>.",
                "Option has unwrap_or(default).",
                "format!(\"{}!\", ...) builds a new String.",
            ],
        },
        Lesson {
            id: "s1-enums",
            stage: S1,
            title: "3. Enums & match",
            mode: Mode::Std,
            text: r####"# Concepts
- Enum variants can carry data: Circle(f64), Rect { w: f64, h: f64 }.
- match must cover every variant. Delete an arm and read the compiler error!
- Use { .. } or (_) to ignore a variant's data.

# Your task
Implement area and describe for the Shape enum. The area of a triangle is 0.5 * base * height."####,
            starter: r####"pub enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Triangle { base: f64, height: f64 },
}

pub fn area(s: &Shape) -> f64 {
    todo!()
}

/// "circle", "rectangle" or "triangle"
pub fn describe(s: &Shape) -> String {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l3_area() {
        assert_eq!(area(&Shape::Rect { w: 3.0, h: 4.0 }), 12.0);
        assert_eq!(area(&Shape::Triangle { base: 3.0, height: 4.0 }), 6.0);
        assert!((area(&Shape::Circle(1.0)) - std::f64::consts::PI).abs() < 1e-9);
    }
    #[test]
    fn l3_describe() {
        assert_eq!(describe(&Shape::Circle(1.0)), "circle");
        assert_eq!(describe(&Shape::Rect { w: 1.0, h: 1.0 }), "rectangle");
        assert_eq!(describe(&Shape::Triangle { base: 1.0, height: 1.0 }), "triangle");
    }
"####,
            solution: r####"pub fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Triangle { base, height } => 0.5 * base * height,
    }
}

pub fn describe(s: &Shape) -> String {
    match s {
        Shape::Circle(_) => "circle".to_string(),
        Shape::Rect { .. } => "rectangle".to_string(),
        Shape::Triangle { .. } => "triangle".to_string(),
    }
}
"####,
            hints: &[
                "Because s is a reference, the bound names (r, w, h...) are references too; arithmetic still works.",
                "std::f64::consts::PI is the constant for pi.",
            ],
        },
        Lesson {
            id: "s1-iterators",
            stage: S1,
            title: "4. Collections & iterators",
            mode: Mode::Std,
            text: r####"# Concepts
- iter().filter().map().sum() is the idiomatic way to process data.
- HashMap::entry(key).or_insert(0) gives you a mutable slot to update.
- split_whitespace() splits text into words.

# Your task
sum_even_squares: add the squares of the even numbers.
word_counts: count words, ignoring case ("A a" counts as 2 x "a")."####,
            starter: r####"use std::collections::HashMap;

pub fn sum_even_squares(xs: &[i32]) -> i32 {
    todo!()
}

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l4_even_squares() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 20);
        assert_eq!(sum_even_squares(&[]), 0);
        assert_eq!(sum_even_squares(&[-2]), 4);
    }
    #[test]
    fn l4_word_counts() {
        let c = word_counts("a b A  b b");
        assert_eq!(c["a"], 2);
        assert_eq!(c["b"], 3);
        assert_eq!(c.len(), 2);
    }
"####,
            solution: r####"use std::collections::HashMap;

pub fn sum_even_squares(xs: &[i32]) -> i32 {
    xs.iter().filter(|x| **x % 2 == 0).map(|x| x * x).sum()
}

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}
"####,
            hints: &[
                "iter() over &[i32] yields &i32. In filter the closure gets &&i32, so **x is the number.",
                "*map.entry(key).or_insert(0) += 1; increments the counter in place.",
            ],
        },
        Lesson {
            id: "s1-errors",
            stage: S1,
            title: "5. Error handling",
            mode: Mode::Std,
            text: r####"# Concepts
- Rust has no exceptions. Functions that can fail return Result<T, E>.
- The ? operator returns early with the error, or unwraps the Ok value.
- map_err converts one error type into another.
- checked_add returns None instead of overflowing.

# Your task
parse_age: parse a u8 (trim whitespace first); errors become Strings.
add_ages: parse both inputs with ? and add them. Overflow must be Err("overflow")."####,
            starter: r####"pub fn parse_age(s: &str) -> Result<u8, String> {
    todo!()
}

pub fn add_ages(a: &str, b: &str) -> Result<u8, String> {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l5_parse_age() {
        assert_eq!(parse_age(" 42 "), Ok(42));
        assert!(parse_age("abc").is_err());
        assert!(parse_age("300").is_err());
        assert!(parse_age("-1").is_err());
    }
    #[test]
    fn l5_add_ages() {
        assert_eq!(add_ages("10", "20"), Ok(30));
        assert_eq!(add_ages("200", "100"), Err("overflow".to_string()));
        assert!(add_ages("x", "1").is_err());
        assert!(add_ages("1", "y").is_err());
    }
"####,
            solution: r####"pub fn parse_age(s: &str) -> Result<u8, String> {
    s.trim().parse::<u8>().map_err(|e| e.to_string())
}

pub fn add_ages(a: &str, b: &str) -> Result<u8, String> {
    let x = parse_age(a)?;
    let y = parse_age(b)?;
    x.checked_add(y).ok_or_else(|| "overflow".to_string())
}
"####,
            hints: &[
                "s.trim().parse::<u8>() returns Result<u8, ParseIntError>; map_err(|e| e.to_string()) converts the error.",
                "checked_add gives Option<u8>; ok_or_else turns None into an Err.",
            ],
        },
        Lesson {
            id: "s1-traits",
            stage: S1,
            title: "6. Traits & generics",
            mode: Mode::Std,
            text: r####"# Concepts
- A trait is a set of methods a type can implement (Rust's interfaces).
- A trait can provide a default method that uses the required ones.
- Box<dyn Animal> stores different types behind one trait.
- fn largest<T: PartialOrd + Copy>: works for any type that can be compared and copied.

# Your task
1. Finish the default method speak().
2. impl Animal for Dog (sound "woof") and for Cat (sound "meow").
3. Implement largest; empty input gives None."####,
            starter: r####"pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;

    /// Default method: "<name> says <sound>"
    fn speak(&self) -> String {
        todo!()
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Cat {
    pub name: String,
}

// TODO: impl Animal for Dog and for Cat

pub fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn l6_dog_and_cat_speak() {
        let d = Dog { name: "Rex".to_string() };
        let c = Cat { name: "Tom".to_string() };
        assert_eq!(d.speak(), "Rex says woof");
        assert_eq!(c.speak(), "Tom says meow");
    }
    #[test]
    fn l6_trait_objects() {
        let zoo: Vec<Box<dyn Animal>> = vec![
            Box::new(Dog { name: "A".to_string() }),
            Box::new(Cat { name: "B".to_string() }),
        ];
        let lines: Vec<String> = zoo.iter().map(|a| a.speak()).collect();
        assert_eq!(lines, vec!["A says woof", "B says meow"]);
    }
    #[test]
    fn l6_largest() {
        assert_eq!(largest(&[3, 9, 2]), Some(9));
        assert_eq!(largest(&[1.5, 0.2]), Some(1.5));
        assert_eq!(largest::<i32>(&[]), None);
    }
"####,
            solution: r####"pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;

    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Cat {
    pub name: String,
}

impl Animal for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn sound(&self) -> String {
        "woof".to_string()
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn sound(&self) -> String {
        "meow".to_string()
    }
}

pub fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut it = xs.iter().copied();
    let mut best = it.next()?;
    for x in it {
        if x > best {
            best = x;
        }
    }
    Some(best)
}
"####,
            hints: &[
                "Type `impl` and press Tab for a snippet, then write: impl Animal for Dog { ... }",
                "In largest, `it.next()?` returns None early for an empty slice.",
            ],
        },
        Lesson {
            id: "s1-todo",
            stage: S1,
            title: "7. Capstone: TodoList model",
            mode: Mode::Std,
            text: r####"# Why this lesson matters
This is the data model the egui lessons build on. Logic that is tested separately from the UI is the key habit for GUI programming.

# Concepts
- struct + impl blocks; private fields with public methods.
- Option/Result helpers: get_mut(i).ok_or(err)?
- Display lets an error print as friendly text.

# Your task
Implement add (trim the title, reject empty), toggle, remove, and remaining (count of not-done tasks)."####,
            starter: r####"use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

#[derive(Debug, PartialEq)]
pub enum TodoError {
    EmptyTitle,
    OutOfRange(usize),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => write!(f, "title cannot be empty"),
            TodoError::OutOfRange(i) => write!(f, "no task at index {i}"),
        }
    }
}

#[derive(Debug, Default)]
pub struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    pub fn add(&mut self, title: &str) -> Result<(), TodoError> {
        todo!()
    }

    pub fn toggle(&mut self, index: usize) -> Result<(), TodoError> {
        todo!()
    }

    pub fn remove(&mut self, index: usize) -> Result<Task, TodoError> {
        todo!()
    }

    pub fn remaining(&self) -> usize {
        todo!()
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }
}
"####,
            tests: r####"
    #[test]
    fn l7_add_trims_and_rejects_empty() {
        let mut l = TodoList::default();
        assert_eq!(l.add("   "), Err(TodoError::EmptyTitle));
        l.add("  buy milk ").unwrap();
        assert_eq!(l.tasks()[0].title, "buy milk");
        assert!(!l.tasks()[0].done);
    }
    #[test]
    fn l7_toggle_and_remaining() {
        let mut l = TodoList::default();
        l.add("a").unwrap();
        l.add("b").unwrap();
        assert_eq!(l.remaining(), 2);
        l.toggle(0).unwrap();
        assert_eq!(l.remaining(), 1);
        l.toggle(0).unwrap();
        assert_eq!(l.remaining(), 2);
    }
    #[test]
    fn l7_out_of_range() {
        let mut l = TodoList::default();
        assert_eq!(l.toggle(0), Err(TodoError::OutOfRange(0)));
        assert_eq!(l.remove(3), Err(TodoError::OutOfRange(3)));
    }
    #[test]
    fn l7_remove_returns_task() {
        let mut l = TodoList::default();
        l.add("x").unwrap();
        let t = l.remove(0).unwrap();
        assert_eq!(t.title, "x");
        assert!(l.tasks().is_empty());
    }
    #[test]
    fn l7_error_messages() {
        assert_eq!(TodoError::EmptyTitle.to_string(), "title cannot be empty");
        assert_eq!(TodoError::OutOfRange(2).to_string(), "no task at index 2");
    }
"####,
            solution: r####"use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

#[derive(Debug, PartialEq)]
pub enum TodoError {
    EmptyTitle,
    OutOfRange(usize),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => write!(f, "title cannot be empty"),
            TodoError::OutOfRange(i) => write!(f, "no task at index {i}"),
        }
    }
}

#[derive(Debug, Default)]
pub struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    pub fn add(&mut self, title: &str) -> Result<(), TodoError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        self.tasks.push(Task { title: title.to_string(), done: false });
        Ok(())
    }

    pub fn toggle(&mut self, index: usize) -> Result<(), TodoError> {
        let t = self.tasks.get_mut(index).ok_or(TodoError::OutOfRange(index))?;
        t.done = !t.done;
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Result<Task, TodoError> {
        if index >= self.tasks.len() {
            return Err(TodoError::OutOfRange(index));
        }
        Ok(self.tasks.remove(index))
    }

    pub fn remaining(&self) -> usize {
        self.tasks.iter().filter(|t| !t.done).count()
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }
}
"####,
            hints: &[
                "Shadow the argument: let title = title.trim();",
                "self.tasks.get_mut(index) returns Option<&mut Task>; ok_or(...)? converts None into your error.",
                "remaining: self.tasks.iter().filter(|t| !t.done).count()",
            ],
        },
        // ------------------------------------------------------------------ Stage 2
        Lesson {
            id: "s2-hello",
            stage: S2,
            title: "8. egui: your first UI",
            mode: Mode::Cargo(Group::Egui),
            text: r####"# How egui works
egui is an IMMEDIATE-MODE GUI: every frame, you describe the whole UI with code. Widgets return a Response that tells you what the user did (clicked, changed...).

The checker runs your UI function headlessly (no window) and inspects the text it drew, so you can verify your UI without opening anything.

NOTE: the first check in this stage downloads and compiles the egui crate. It can take a few minutes; later checks are fast.

# Useful calls
- ui.heading("text")
- ui.label("text") or ui.label(format!("..."))
- ui.horizontal(|ui| { ... }) lays children out in a row
- ui.text_edit_singleline(&mut some_string)

# Your task
Complete greeting_ui as described in the comments."####,
            starter: r####"pub fn greeting_ui(ui: &mut egui::Ui, name: &mut String) {
    // 1. A heading that says "Hello egui"
    // 2. A horizontal row: label "Name:" and a single-line text edit bound to `name`
    // 3. A label "Hi <name>!", or "Hi stranger!" when name is empty
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn e1_shows_heading_and_greeting() {
        let mut name = String::from("Ferris");
        let text = render(|ui| greeting_ui(ui, &mut name));
        assert!(text.contains("Hello egui"), "heading missing; UI drew: {text:?}");
        assert!(text.contains("Name:"), "'Name:' label missing; UI drew: {text:?}");
        assert!(text.contains("Hi Ferris!"), "greeting missing; UI drew: {text:?}");
    }
    #[test]
    fn e1_empty_name() {
        let mut name = String::new();
        let text = render(|ui| greeting_ui(ui, &mut name));
        assert!(text.contains("Hi stranger!"), "UI drew: {text:?}");
    }
"####,
            solution: r####"pub fn greeting_ui(ui: &mut egui::Ui, name: &mut String) {
    ui.heading("Hello egui");
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.text_edit_singleline(name);
    });
    if name.is_empty() {
        ui.label("Hi stranger!");
    } else {
        ui.label(format!("Hi {name}!"));
    }
}
"####,
            hints: &[
                "Inside the horizontal closure the parameter is a new `ui`; use that one.",
                "`name` is already a &mut String, so pass it straight to text_edit_singleline(name).",
            ],
        },
        Lesson {
            id: "s2-state",
            stage: S2,
            title: "9. egui: state & buttons",
            mode: Mode::Cargo(Group::Egui),
            text: r####"# Concepts
- App state lives in your own struct; the UI function reads and mutates it each frame.
- A button returns a Response: `if ui.button("Click me").clicked() { ... }`
- Keep logic in methods (click) and keep ui() thin. Logic is easier to test.

# Your task
Implement Counter::click and Counter::ui. The label reads "Clicked 0 times", "Clicked 1 time", "Clicked 2 times"."####,
            starter: r####"#[derive(Default)]
pub struct Counter {
    pub clicks: u32,
}

impl Counter {
    pub fn click(&mut self) {
        todo!()
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // - a button labelled "Click me" that calls self.click() when clicked
        // - a label: "Clicked N times" (but "Clicked 1 time" for exactly one)
        todo!()
    }
}
"####,
            tests: r####"
    #[test]
    fn e2_click_increments() {
        let mut c = Counter::default();
        c.click();
        c.click();
        assert_eq!(c.clicks, 2);
    }
    #[test]
    fn e2_ui_shows_button_and_plural_label() {
        let mut c = Counter { clicks: 0 };
        let text = render(|ui| c.ui(ui));
        assert!(text.contains("Click me"), "button missing; UI drew: {text:?}");
        assert!(text.contains("Clicked 0 times"), "UI drew: {text:?}");
        let mut c = Counter { clicks: 3 };
        assert!(render(|ui| c.ui(ui)).contains("Clicked 3 times"));
    }
    #[test]
    fn e2_singular() {
        let mut c = Counter { clicks: 1 };
        let text = render(|ui| c.ui(ui));
        assert!(text.contains("Clicked 1 time"), "UI drew: {text:?}");
        assert!(!text.contains("Clicked 1 times"), "should be singular: {text:?}");
    }
"####,
            solution: r####"#[derive(Default)]
pub struct Counter {
    pub clicks: u32,
}

impl Counter {
    pub fn click(&mut self) {
        self.clicks += 1;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if ui.button("Click me").clicked() {
            self.click();
        }
        let word = if self.clicks == 1 { "time" } else { "times" };
        ui.label(format!("Clicked {} {}", self.clicks, word));
    }
}
"####,
            hints: &[
                "ui.button(...) returns a Response; .clicked() is true on the frame the click happens.",
                "Pick the word first: let word = if self.clicks == 1 { \"time\" } else { \"times\" };",
            ],
        },
        Lesson {
            id: "s2-todo",
            stage: S2,
            title: "10. egui: the Todo app",
            mode: Mode::Cargo(Group::Egui),
            text: r####"# Concepts
- ui.checkbox(&mut bool, "label") edits a bool and returns a Response.
- ui.colored_label(egui::Color32::RED, "text") shows an error in red.
- You cannot mutate a Vec while iterating over a shared borrow of it; `for item in &mut self.items` gives mutable access to each item.

# Your task
Build TodoView. add() trims the input, rejects empty text with Err("title cannot be empty"), pushes an unchecked item and clears the input. ui() shows:
- the heading "Todo"
- a text box bound to self.input and an "Add" button (clicking it calls add(); store any error in self.error)
- the error in red when there is one
- one checkbox per item labelled with its title
- a label "N remaining"."####,
            starter: r####"pub struct Item {
    pub title: String,
    pub done: bool,
}

#[derive(Default)]
pub struct TodoView {
    pub items: Vec<Item>,
    pub input: String,
    pub error: Option<String>,
}

impl TodoView {
    pub fn add(&mut self) -> Result<(), String> {
        todo!()
    }

    pub fn remaining(&self) -> usize {
        todo!()
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        todo!()
    }
}
"####,
            tests: r####"
    #[test]
    fn e3_add_logic() {
        let mut t = TodoView::default();
        t.input = "  milk ".into();
        t.add().unwrap();
        assert_eq!(t.items[0].title, "milk");
        assert!(!t.items[0].done);
        assert!(t.input.is_empty());
        t.input = "   ".into();
        assert_eq!(t.add(), Err("title cannot be empty".to_string()));
        assert_eq!(t.items.len(), 1);
    }
    #[test]
    fn e3_remaining() {
        let mut t = TodoView::default();
        t.items = vec![
            Item { title: "a".into(), done: false },
            Item { title: "b".into(), done: true },
            Item { title: "c".into(), done: false },
        ];
        assert_eq!(t.remaining(), 2);
    }
    #[test]
    fn e3_renders_items_and_count() {
        let mut t = TodoView::default();
        t.items = vec![
            Item { title: "write code".into(), done: false },
            Item { title: "drink tea".into(), done: true },
        ];
        let text = render(|ui| t.ui(ui));
        assert!(text.contains("Todo"), "heading missing: {text:?}");
        assert!(text.contains("Add"), "Add button missing: {text:?}");
        assert!(text.contains("write code") && text.contains("drink tea"), "items missing: {text:?}");
        assert!(text.contains("1 remaining"), "counter missing: {text:?}");
    }
    #[test]
    fn e3_shows_error() {
        let mut t = TodoView::default();
        t.error = Some("title cannot be empty".into());
        let text = render(|ui| t.ui(ui));
        assert!(text.contains("title cannot be empty"), "error not shown: {text:?}");
    }
"####,
            solution: r####"pub struct Item {
    pub title: String,
    pub done: bool,
}

#[derive(Default)]
pub struct TodoView {
    pub items: Vec<Item>,
    pub input: String,
    pub error: Option<String>,
}

impl TodoView {
    pub fn add(&mut self) -> Result<(), String> {
        let title = self.input.trim();
        if title.is_empty() {
            return Err("title cannot be empty".to_string());
        }
        self.items.push(Item { title: title.to_string(), done: false });
        self.input.clear();
        Ok(())
    }

    pub fn remaining(&self) -> usize {
        self.items.iter().filter(|i| !i.done).count()
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Todo");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.input);
            if ui.button("Add").clicked() {
                self.error = self.add().err();
            }
        });
        if let Some(e) = &self.error {
            ui.colored_label(egui::Color32::RED, e);
        }
        for item in &mut self.items {
            ui.checkbox(&mut item.done, item.title.as_str());
        }
        ui.label(format!("{} remaining", self.remaining()));
    }
}
"####,
            hints: &[
                "Do the logic methods first; ui() then just calls them.",
                "self.error = self.add().err();  (Result::err() turns Err(e) into Some(e) and Ok into None)",
                "for item in &mut self.items { ui.checkbox(&mut item.done, item.title.as_str()); }",
            ],
        },
        // ------------------------------------------------------------------ Stage 3
        Lesson {
            id: "s3-serde",
            stage: S3,
            title: "11. serde & JSON",
            mode: Mode::Cargo(Group::Net),
            text: r####"# Concepts
- serde converts Rust structs to and from formats like JSON. You opt in with #[derive(Serialize, Deserialize)].
- serde_json::to_string(&value) -> Result<String, _>; serde_json::from_str::<T>(text) -> Result<T, _>.
- The compiler tells you exactly which derive is missing. Read it.

NOTE: the first check in this stage downloads and compiles serde and reqwest (a few minutes).

# Your task
Add the derives to Task and implement to_json and from_json."####,
            starter: r####"use serde::{Deserialize, Serialize};

// TODO: derive Debug, PartialEq, Serialize, Deserialize
pub struct Task {
    pub title: String,
    pub done: bool,
}

pub fn to_json(task: &Task) -> String {
    todo!()
}

pub fn from_json(s: &str) -> Result<Task, serde_json::Error> {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn n1_to_json() {
        let t = Task { title: "write".into(), done: false };
        assert_eq!(to_json(&t), r#"{"title":"write","done":false}"#);
    }
    #[test]
    fn n1_roundtrip() {
        let t = Task { title: "round trip".into(), done: true };
        assert_eq!(from_json(&to_json(&t)).unwrap(), t);
    }
    #[test]
    fn n1_bad_json_is_an_error_not_a_panic() {
        assert!(from_json("not json").is_err());
        assert!(from_json(r#"{"title":"x"}"#).is_err()); // missing field `done`
    }
"####,
            solution: r####"use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

pub fn to_json(task: &Task) -> String {
    serde_json::to_string(task).unwrap()
}

pub fn from_json(s: &str) -> Result<Task, serde_json::Error> {
    serde_json::from_str(s)
}
"####,
            hints: &[
                "#[derive(Debug, PartialEq, Serialize, Deserialize)] goes on the line above `pub struct`.",
                "serde_json::to_string(task) returns a Result; .unwrap() is fine here because serialising this struct cannot fail.",
            ],
        },
        Lesson {
            id: "s3-parse",
            stage: S3,
            title: "12. Parsing an API response",
            mode: Mode::Cargo(Group::Net),
            text: r####"# Concepts
- Real APIs return JSON with null values and extra fields. Option<T> models "may be null / missing"; unknown fields are ignored by default.
- Option<String>::as_deref() gives Option<&str>, handy with unwrap_or.

# Sample JSON (a GitHub repository)
{"full_name":"rust-lang/rust","description":null,"stargazers_count":42,"language":"Rust","id":724712}

# Your task
Finish the Repo struct (description and language may be null; stargazers_count is a non-negative whole number: u64), implement parse_repo (errors as Strings) and summary.
summary format: "rust-lang/rust (Rust) - 42 stars", and "(unknown)" when language is null."####,
            starter: r####"use serde::Deserialize;

#[derive(Debug, PartialEq, Deserialize)]
pub struct Repo {
    pub full_name: String,
    // TODO: description: may be null
    // TODO: stargazers_count: whole number >= 0
    // TODO: language: may be null
}

pub fn parse_repo(json: &str) -> Result<Repo, String> {
    todo!()
}

pub fn summary(r: &Repo) -> String {
    todo!()
}
"####,
            tests: r####"
    #[test]
    fn n2_parses_nulls_and_ignores_extra_fields() {
        let json = r#"{"full_name":"rust-lang/rust","description":null,"stargazers_count":42,"language":"Rust","id":724712}"#;
        let r = parse_repo(json).unwrap();
        assert_eq!(r.full_name, "rust-lang/rust");
        assert_eq!(r.description, None);
        assert_eq!(r.stargazers_count, 42);
        assert_eq!(r.language.as_deref(), Some("Rust"));
    }
    #[test]
    fn n2_missing_required_field_is_error() {
        assert!(parse_repo(r#"{"description":"x"}"#).is_err());
        assert!(parse_repo("{{{").is_err());
    }
    #[test]
    fn n2_summary() {
        let r = Repo {
            full_name: "a/b".into(),
            description: None,
            stargazers_count: 7,
            language: Some("Go".into()),
        };
        assert_eq!(summary(&r), "a/b (Go) - 7 stars");
        let r = Repo { language: None, ..r };
        assert_eq!(summary(&r), "a/b (unknown) - 7 stars");
    }
"####,
            solution: r####"use serde::Deserialize;

#[derive(Debug, PartialEq, Deserialize)]
pub struct Repo {
    pub full_name: String,
    pub description: Option<String>,
    pub stargazers_count: u64,
    pub language: Option<String>,
}

pub fn parse_repo(json: &str) -> Result<Repo, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

pub fn summary(r: &Repo) -> String {
    format!(
        "{} ({}) - {} stars",
        r.full_name,
        r.language.as_deref().unwrap_or("unknown"),
        r.stargazers_count
    )
}
"####,
            hints: &[
                "pub description: Option<String>, and the same shape for language.",
                "serde_json::from_str(json).map_err(|e| e.to_string())",
            ],
        },
        Lesson {
            id: "s3-reqwest",
            stage: S3,
            title: "13. reqwest: HTTP client",
            mode: Mode::Cargo(Group::Net),
            text: r####"# Concepts
- reqwest::blocking::Client is the simplest HTTP client (it blocks until the response arrives).
- A builder pattern configures the client: Client::builder().user_agent("x").build()?
- error_for_status() turns HTTP 404/500 responses into Err.
- .json::<T>() parses the response body with serde.

# How this is checked WITHOUT the internet
The tests start a tiny HTTP server on your own machine (127.0.0.1) and point fetch_repo at it. They verify that you send GET /repos/<name>, that you send a User-Agent header "rustcourse" (GitHub rejects requests without one), that you parse the JSON, and that a 404 is an error.

# Your task
Implement fetch_repo."####,
            starter: r####"use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Repo {
    pub full_name: String,
    pub stargazers_count: u64,
}

/// GET {base}/repos/{name} and parse the JSON body.
pub fn fetch_repo(base: &str, name: &str) -> Result<Repo, reqwest::Error> {
    // 1. build a reqwest::blocking::Client with user_agent("rustcourse")
    // 2. send a GET request to the URL
    // 3. turn HTTP errors (404, 500...) into Err
    // 4. parse the body as JSON into a Repo
    todo!()
}
"####,
            tests: r####"
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Starts a one-shot HTTP server; returns its base URL and a handle yielding the raw request text.
    fn serve_once(status: &'static str, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = Vec::new();
            let mut buf = [0u8; 1024];
            loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                req.extend_from_slice(&buf[..n]);
                if n == 0 || req.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            String::from_utf8_lossy(&req).to_string()
        });
        (format!("http://{addr}"), handle)
    }

    #[test]
    fn n3_fetches_and_parses() {
        let (base, handle) = serve_once("200 OK", r#"{"full_name":"a/b","stargazers_count":7,"extra":true}"#);
        let repo = fetch_repo(&base, "a/b").expect("request should succeed");
        assert_eq!(repo, Repo { full_name: "a/b".into(), stargazers_count: 7 });
        let req = handle.join().unwrap().to_lowercase();
        assert!(req.starts_with("get /repos/a/b "), "wrong request line: {req:?}");
        assert!(req.contains("user-agent: rustcourse"), "missing User-Agent header: {req:?}");
    }

    #[test]
    fn n3_http_error_status_is_an_error() {
        let (base, _handle) = serve_once("404 Not Found", r#"{"message":"Not Found"}"#);
        assert!(fetch_repo(&base, "no/such").is_err(), "a 404 must become Err (use error_for_status)");
    }

    #[test]
    fn n3_bad_json_is_an_error() {
        let (base, _handle) = serve_once("200 OK", "this is not json");
        assert!(fetch_repo(&base, "a/b").is_err());
    }
"####,
            solution: r####"pub fn fetch_repo(base: &str, name: &str) -> Result<Repo, reqwest::Error> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("rustcourse")
        .build()?;
    client
        .get(format!("{base}/repos/{name}"))
        .send()?
        .error_for_status()?
        .json::<Repo>()
}
"####,
            hints: &[
                "Every step returns a Result with reqwest::Error, so chain them with ?.",
                "client.get(url).send()?.error_for_status()?.json::<Repo>()",
                "If tests hang or fail strangely, check that a system HTTP proxy is not intercepting 127.0.0.1.",
            ],
        },
        Lesson {
            id: "s3-threads",
            stage: S3,
            title: "14. Background work for a GUI",
            mode: Mode::Std,
            text: r####"# The rule of GUI programming
Never block inside ui(): the window would freeze. Instead:
1. Run slow work (like an HTTP request) on a background thread.
2. Send the result back through a channel.
3. Each frame, POLL the channel without blocking (try_recv).

# Concepts
- std::sync::mpsc::channel() returns (Sender, Receiver).
- thread::spawn(move || { ... }) moves the Sender into the thread.
- rx.try_recv() returns immediately: Ok(value) if something arrived, Err otherwise.

# Your task
spawn_work must return IMMEDIATELY (tests check that) and deliver the closure's result through the Receiver. poll is the non-blocking check you would call each frame."####,
            starter: r####"use std::sync::mpsc::{self, Receiver};
use std::thread;

pub fn spawn_work<F>(work: F) -> Receiver<Result<String, String>>
where
    F: FnOnce() -> Result<String, String> + Send + 'static,
{
    todo!()
}

/// Non-blocking: Some(result) if the work has finished, None otherwise.
pub fn poll(rx: &Receiver<Result<String, String>>) -> Option<Result<String, String>> {
    todo!()
}
"####,
            tests: r####"
    use std::time::{Duration, Instant};

    fn wait_for(rx: &Receiver<Result<String, String>>) -> Option<Result<String, String>> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if let Some(r) = poll(rx) {
                return Some(r);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        None
    }

    #[test]
    fn n4_returns_immediately_and_delivers_later() {
        let started = Instant::now();
        let rx = spawn_work(|| {
            std::thread::sleep(Duration::from_millis(300));
            Ok("done".to_string())
        });
        assert!(started.elapsed() < Duration::from_millis(150), "spawn_work must not block");
        assert_eq!(poll(&rx), None, "result should not be ready yet");
        assert_eq!(wait_for(&rx), Some(Ok("done".to_string())));
    }

    #[test]
    fn n4_errors_are_delivered_too() {
        let rx = spawn_work(|| Err("boom".to_string()));
        assert_eq!(wait_for(&rx), Some(Err("boom".to_string())));
    }
"####,
            solution: r####"pub fn spawn_work<F>(work: F) -> Receiver<Result<String, String>>
where
    F: FnOnce() -> Result<String, String> + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(work());
    });
    rx
}

pub fn poll(rx: &Receiver<Result<String, String>>) -> Option<Result<String, String>> {
    rx.try_recv().ok()
}
"####,
            hints: &[
                "let (tx, rx) = mpsc::channel(); then spawn a thread with `move ||` that owns tx.",
                "Inside the thread: let _ = tx.send(work());  and return rx from spawn_work.",
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn lesson_ids_are_unique_and_content_is_filled_in() {
        let all = all();
        let ids: HashSet<_> = all.iter().map(|l| l.id).collect();
        assert_eq!(ids.len(), all.len());
        for l in &all {
            assert!(!l.text.is_empty() && !l.starter.is_empty() && !l.tests.is_empty(), "{}", l.id);
            assert!(!l.solution.is_empty() && !l.hints.is_empty(), "{}", l.id);
            assert!(l.tests.contains("#[test]"), "{} has no tests", l.id);
            assert!(l.starter.contains("todo!()") || l.starter.contains("TODO"), "{}", l.id);
        }
    }
}
