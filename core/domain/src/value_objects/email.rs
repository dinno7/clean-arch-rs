use crate::Result;
use std::fmt::Display;

use crate::errors::email::EmailErrors;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn new(email: &str) -> Result<Self> {
        if email.is_empty() {
            return Err(EmailErrors::Empty.into());
        }

        if !email.contains("@") {
            return Err(EmailErrors::Invalid(email.to_string()).into());
        }
        let normalized_email = email.trim().to_lowercase();

        Ok(Self(normalized_email))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl Display for Email {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_invalid_email() {
        let e = Email::new("");
        assert_eq!(e, Err(EmailErrors::Empty.into()));

        let e = Email::new("invalidemail");
        assert_eq!(
            e,
            Err(EmailErrors::Invalid("invalidemail".to_string()).into())
        );
    }

    #[test]
    fn email_lowercase() {
        let e = Email::new("DiNNo@gmail.com").unwrap();
        assert_eq!(e.value(), "dinno@gmail.com");
    }

    #[test]
    fn email_trim() {
        let e = Email::new("   dinno@gmail.com    ").unwrap();
        assert_eq!(e.value(), "dinno@gmail.com");
    }
}
