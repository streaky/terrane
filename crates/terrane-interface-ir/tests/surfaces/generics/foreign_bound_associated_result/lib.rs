use protocol::{Failure, Request as Command};
pub fn execute<C: Command>(command: C) -> Result<C::Response, Failure> { command.execute() }
