use date_types::Moment;

#[derive(Debug)]
pub struct ParseError(std::num::ParseIntError);

impl std::fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, formatter)
    }
}

impl std::error::Error for ParseError {}

pub fn parse_date(text: &str) -> Result<Moment, ParseError> {
    text.parse().map(Moment::from_seconds).map_err(ParseError)
}

pub fn format_date(moment: Moment) -> String { moment.seconds().to_string() }
