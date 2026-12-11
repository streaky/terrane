#[derive(Clone)]
pub struct PublicPoint { pub x: i64 }

pub enum PointChoice<T> {
    TextValue(T),
    HttpValue(T),
    HTTPValue(T),
    HttpValueVariant3(T),
}

pub struct PointRecords([PublicPoint; 1]);

impl PointRecords {
    pub fn collision(&self, arm: i64) -> Option<PointChoice<&[PublicPoint]>> {
        match arm {
            1 => Some(PointChoice::HttpValue(&self.0)),
            2 => Some(PointChoice::HTTPValue(&self.0)),
            3 => Some(PointChoice::HttpValueVariant3(&self.0)),
            _ => None,
        }
    }
}
