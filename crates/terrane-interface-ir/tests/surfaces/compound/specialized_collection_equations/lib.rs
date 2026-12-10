use std::collections::{BTreeMap, BTreeSet};
pub trait Request { type Response; fn execute(self) -> Option<Self::Response>; }
pub struct Batch<T>(T);
impl<T> Request for Batch<Vec<T>> { type Response = T; fn execute(self) -> Option<T> { self.0.into_iter().next() } }
impl<T> Request for Batch<BTreeMap<String,T>> { type Response = T; fn execute(self) -> Option<T> { self.0.into_values().next() } }
impl<T> Request for Batch<BTreeSet<T>> { type Response = usize; fn execute(self) -> Option<usize> { Some(self.0.len()) } }
