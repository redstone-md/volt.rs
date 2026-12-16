use voltrs::{Error, Result};

/// Input rules shared by sign-up, settings and password reset, reported per form field.
#[derive(Default)]
pub struct Validator {
    errors: Vec<(&'static str, &'static str)>,
}

impl Validator {
    pub fn name(mut self, name: &str) -> Self {
        if name.trim().is_empty() || name.trim().chars().count() > 60 {
            self.errors.push(("name", "Enter a name of up to 60 characters"));
        }
        self
    }

    pub fn email(mut self, email: &str) -> Self {
        let valid = email.len() <= 254
            && email.split_once('@').is_some_and(|(local, domain)| {
                !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
            });
        if !valid {
            self.errors.push(("email", "Enter a valid email address"));
        }
        self
    }

    pub fn password(mut self, field: &'static str, password: &str) -> Self {
        if !(8..=128).contains(&password.chars().count()) {
            self.errors.push((field, "Use 8 to 128 characters"));
        }
        self
    }

    pub fn check(self) -> Result<()> {
        if self.errors.is_empty() { Ok(()) } else { Err(Error::validation(self.errors)) }
    }
}

/// Emails are compared case-insensitively and without surrounding spaces.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}
