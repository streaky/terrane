pub struct Record { text: String }

pub fn take_text(record: &mut Record) -> String {
    std::mem::replace(&mut record.text, String::from("replacement"))
}
