use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

#[derive(Debug)]
pub struct SinkError(&'static str);

impl std::fmt::Display for SinkError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for SinkError {}

pub struct Incoming(Receiver<String>);
pub struct Outgoing { _sender: SyncSender<String> }

pub struct SplitEndpoints {
    incoming: Option<Incoming>,
    outgoing: Option<Outgoing>,
}

impl SplitEndpoints {
    pub fn take_incoming(&mut self) -> Result<Incoming, SinkError> {
        self.incoming.take().ok_or(SinkError("incoming endpoint already taken"))
    }

    pub fn take_outgoing(self) -> Result<Outgoing, SinkError> {
        self.outgoing.ok_or(SinkError("outgoing endpoint already taken"))
    }
}

pub struct Duplex(i64);

impl Duplex {
    pub fn split(self) -> Result<SplitEndpoints, SinkError> {
        let capacity = usize::try_from(self.0).map_err(|_| SinkError("invalid capacity"))?;
        let (sender, receiver) = sync_channel(capacity);
        Ok(SplitEndpoints {
            incoming: Some(Incoming(receiver)),
            outgoing: Some(Outgoing { _sender: sender }),
        })
    }
}

pub fn duplex(capacity: i64) -> Duplex { Duplex(capacity) }

pub async fn drain(incoming: Incoming) -> String {
    let mut values = incoming.0.try_iter();
    let Some(mut output) = values.next() else { return String::new() };
    for value in values {
        output.push('|');
        output.push_str(&value);
    }
    output
}
