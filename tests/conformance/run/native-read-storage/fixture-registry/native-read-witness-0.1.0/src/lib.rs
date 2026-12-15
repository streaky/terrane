pub fn same_text(left: &str, right: &str) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
}
pub fn same_string(left: &String, right: &String) -> bool {
    std::ptr::eq(left, right)
}
pub fn same_bytes(left: &Vec<u8>, right: &Vec<u8>) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
}
pub fn owned_text(mut text: String) -> String {
    text.push('!');
    text
}
#[derive(Clone)]
pub struct Record {
    pub text: String,
    pub data: Vec<u8>,
    pub texts: Vec<String>,
}
impl Record {
    pub fn new() -> Self {
        Self {
            text: String::from("native storage"),
            data: vec![65, 66, 67],
            texts: vec![String::from("native list")],
        }
    }
    pub fn same(&self, text: &str) -> bool {
        same_text(&self.text, text)
    }
    pub fn update(&mut self) {
        self.text.push('!');
        self.data[0] = 90;
    }
    pub fn inspect(text: &str, other: &str) -> bool {
        same_text(text, other)
    }
    pub fn set_first(&self, items: &mut Vec<String>) {
        items[0].clone_from(&self.text);
    }
    pub fn read_checked(&self, first: &[String], count: u8, second: &[String]) -> bool {
        first.len() + second.len() == usize::from(count)
    }
    pub async fn echo_after_yield(&self, text: &str) -> String {
        same_after_yield(text, text).await;
        format!("{}/{text}", self.text)
    }
}
pub async fn same_after_yield(left: &str, right: &str) -> bool {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if yielded {
            std::task::Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    }).await;
    same_text(left, right)
}
pub fn same_sequence(left: &[String], right: &[String]) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr())
}
pub fn same_generic<T: AsRef<str>>(left: &T, right: &T) -> bool {
    same_text(left.as_ref(), right.as_ref())
}
pub fn update_record(record: &mut Record) {
    record.update();
}
pub async fn echo_after_yield(text: &str) -> String {
    same_after_yield(text, text).await;
    text.to_owned()
}
pub trait Inspect: Send + Sync {
    fn marker(&self) -> bool;
    fn inspect_text(&self, left: &str, right: &str) -> bool {
        same_text(left, right)
    }
    fn inspect_strings(&self, left: &[String], right: &[String]) -> bool {
        same_sequence(left, right)
    }
    fn replace(&self, items: &mut Vec<String>, text: String) {
        items[0] = text;
    }
}
pub fn take_text(record: &mut Record) -> String {
    std::mem::replace(&mut record.text, String::from("replacement"))
}
pub fn join_text(left: &str, right: &str) -> String {
    format!("{left}|{right}")
}
pub fn join_four(first: &str, second: &str, third: &str, fourth: &str) -> String {
    format!("{first}|{second}|{third}|{fourth}")
}
#[derive(Clone)]
pub struct ReadObservation {
    pub address: u64,
    pub first: String,
}
pub fn sequence_address(items: &[String]) -> u64 {
    items.as_ptr() as u64
}
pub async fn read_sequence_after_yield(items: &[String]) -> ReadObservation {
    same_after_yield("", "").await;
    ReadObservation {
        address: sequence_address(items),
        first: items[0].clone(),
    }
}

pub fn same_vector(left: &Vec<String>, right: &[String]) -> bool {
    same_sequence(left, right)
}
pub fn take_vector(items: Vec<String>) -> u64 {
    sequence_address(&items)
}
pub fn replace_first(items: &mut Vec<String>, text: String) {
    items[0] = text;
}
pub fn copy_first(source: &[String], destination: &mut Vec<String>) {
    destination[0].clone_from(&source[0]);
}
pub fn swap_pair(items: &mut [String]) {
    items.swap(0, 1);
}
pub fn append_failure(items: &mut Vec<String>) -> Result<(), String> {
    items.push(String::from("committed"));
    Err(String::from("after append"))
}
pub fn append_byte(items: &mut Vec<u8>) {
    items.push(b'D');
}
pub fn reset_byte(items: &mut [u8]) -> bool {
    items[0] = b'Z';
    items == b"ZBCD"
}
pub fn join_sequences(first: &[String], second: Vec<String>, third: &[String]) -> String {
    join_four(&first[0], &second[0], &third[0], "done")
}
pub async fn replace_after_yield(items: &mut Vec<String>, text: String) {
    same_after_yield("", "").await;
    replace_first(items, text);
}

pub struct Ticket(String);
pub fn tickets() -> Vec<Ticket> {
    vec![Ticket(String::from("ticket"))]
}
pub fn check_tickets(items: &[Ticket]) -> bool {
    items[0].0 == "ticket"
}
pub fn add_ticket(items: &mut Vec<Ticket>) {
    items.push(Ticket(String::from("extra")));
}
pub fn take_tickets(items: Vec<Ticket>) -> String {
    items.into_iter().last().unwrap().0
}
pub async fn check_after_yield(items: &[Ticket]) -> bool {
    same_after_yield("", "").await;
    check_tickets(items)
}
pub async fn check_both_after_yield(items: &[Ticket], text: &str) -> bool {
    same_after_yield(text, text).await && check_tickets(items)
}
