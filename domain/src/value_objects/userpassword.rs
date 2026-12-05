use crate::errors;
// use crate::traits::ValidateInstanceState;
use argon2;
use argon2::password_hash::{PasswordHasher, SaltString};
use string_from::Str;

#[derive(Debug, Clone)]
pub struct UserPassword {
    pub value: String,
    // minimal_length: usize,
    // maximum_length: usize,
}

impl UserPassword {
    pub fn new(
        value: String,
        b64_salt_string: Option<&str>,
        minimal_length: Option<usize>,
        maximum_length: Option<usize>,
    ) -> Result<Self, errors::UserPasswordError> {
        Ok(Self {
            value: match b64_salt_string {
                Some(b64_string) => match SaltString::from_b64(b64_string) {
                    Err(e) => return Err(errors::UserPasswordError::InvalidBase64(e.to_string())),
                    Ok(salt_string) => {
                        match argon2::Argon2::default()
                            .hash_password(value.as_bytes(), &salt_string)
                        {
                            Err(_) => return Err(errors::UserPasswordError::NotAbleToHash),
                            Ok(salted_value) => {
                                if value.is_empty() {
                                    return Err(errors::UserPasswordError::InvalidValue(Str!(
                                        "password value cannot be blank"
                                    )));
                                } else if value.len() < minimal_length.unwrap_or(16) {
                                    return Err(errors::UserPasswordError::InvalidValue(Str!(
                                        "too short"
                                    )));
                                } else if value.len() > maximum_length.unwrap_or(24) {
                                    return Err(errors::UserPasswordError::InvalidValue(Str!(
                                        "too long"
                                    )));
                                } else {
                                    salted_value.to_string()
                                }
                            }
                        }
                    }
                },
                None => {
                    if value.is_empty() {
                        return Err(errors::UserPasswordError::InvalidValue(Str!(
                            "password value cannot be blank"
                        )));
                    } else {
                        value
                    }
                }
            },
            // minimal_length: minimal_length.unwrap_or(16),
            // maximum_length: maximum_length.unwrap_or(24),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use string_from::Str;

    /// somehow an empty password string was recovered from the storage layer
    #[test]
    fn blank_salted_password() {
        let p = UserPassword::new(Str!(""), None, None, None);
        assert!(p.is_err())
    }

    #[test]
    fn new_blank_password() {
        let s_b64 = "c2VjcmV0IHNhbHQgcGhyYXNl"; // "secret salt phrase"
        let p = UserPassword::new(Str!(""), Some(s_b64), None, None);
        assert!(p.is_err())
    }

    /// validates the workflow of recovery an already salted password from
    /// the storage layer
    #[test]
    fn already_salted_password() {
        let p = UserPassword::new(Str!("vvvvvvvvvvvvvvvv"), None, None, None);
        assert!(p.is_ok());
        assert_eq!(p.unwrap().value, "vvvvvvvvvvvvvvvv");
    }

    #[test]
    fn password_is_too_short_verification_for_salted_string() {
        let p = UserPassword::new(Str!("vvvvvvvvvvvvvvv"), None, None, None);
        assert!(p.is_ok());
    }

    #[test]
    fn password_is_too_long_verification_for_salted_string() {
        let p = UserPassword::new(Str!("vvvvvvvvvvvvvvvvvvvvvvvvv"), None, None, None);
        assert!(p.is_ok());
    }

    #[test]
    fn new_password_is_too_short() {
        let s_b64 = "c2VjcmV0IHNhbHQgcGhyYXNl"; // "secret salt phrase"
        let p = UserPassword::new(Str!("vvvvvvvvvvvvvvv"), Some(s_b64), None, None);
        assert!(p.is_err());
    }

    #[test]
    fn new_password_is_too_long() {
        let s_b64 = "c2VjcmV0IHNhbHQgcGhyYXNl"; // "secret salt phrase"
        let p = UserPassword::new(Str!("vvvvvvvvvvvvvvvvvvvvvvvvv"), Some(s_b64), None, None);
        assert!(p.is_err());
    }

    #[test]
    fn correctly_salted_password_matches() {
        let s_b64 = "c2VjcmV0IHNhbHQgcGhyYXNl"; // "secret salt phrase"
        let p = UserPassword::new(Str!("1234567890123456"), Some(s_b64), None, None);
        let expected_hash = "$argon2id$v=19$m=19456,t=2,p=1$c2VjcmV0IHNhbHQgcGhyYXNl$JTO8y5We+w7equtpsBQg/T1sffbD3k5I1KNOT5IMoHo";
        assert!(p.is_ok());
        assert_eq!(p.unwrap().value, expected_hash,);
    }

    #[test]
    fn invalid_salt_b64_string() {
        let s_b64 = "@"; // "secret salt phrase"
        assert!(UserPassword::new(Str!("1234567890123456"), Some(s_b64), None, None).is_err());
    }
}
