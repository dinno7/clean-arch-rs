use std::fmt::Debug;

#[cfg(test)]
use mockall::automock;

use crate::Result;

#[cfg_attr(test, automock)]
pub trait Hasher: Debug + Send + Sync {
    fn hash(&self, input: &str) -> Result<String>;
    fn compare(&self, input: &str, hashed: &str) -> Result<bool>;
}
