use std::fmt::Debug;

use crate::Result;

pub trait Hasher: Debug + Send + Sync {
    fn hash(&self, input: &str) -> Result<String>;
    fn compare(&self, input: &str, hashed: &str) -> Result<bool>;
}
