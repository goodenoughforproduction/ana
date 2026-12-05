use crate::errors;
use crate::traits::ValidateInstanceState;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct Username {
    pub value: String,
}

impl Username {
    pub fn new(value: String) -> Result<Self, errors::UsernameError> {
        let s = Self { value };
        s.validate()?;
        Ok(s)
    }
}

impl ValidateInstanceState<errors::UsernameError> for Username {
    fn validate(&self) -> Result<(), errors::UsernameError> {
        match email_address::EmailAddress::from_str(&self.value) {
            Ok(_) => Ok(()),
            Err(e) => Err(errors::UsernameError::InvalidValue(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use string_from::Str;
    #[test]
    fn invalid_email() {
        assert!(Username::new(Str!("foo")).is_err());
    }
}
