use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ContactRequest {
    pub name: String,
    pub email: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactMessage {
    pub name: String,
    pub email: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactValidationError {
    pub errors: BTreeMap<&'static str, Vec<&'static str>>,
}

pub fn validate_contact(input: ContactRequest) -> Result<ContactMessage, ContactValidationError> {
    let name = input.name.trim();
    let email = input.email.trim();
    let message = input.message.trim();

    let mut errors = BTreeMap::new();

    let name_len = name.chars().count();
    if name_len == 0 {
        add_error(&mut errors, "name", "must not be blank");
    } else if name_len > 120 {
        add_error(&mut errors, "name", "must be at most 120 characters");
    }

    if !is_basic_valid_email(email) {
        add_error(&mut errors, "email", "must be a valid email address");
    }

    let message_len = message.chars().count();
    if message_len == 0 {
        add_error(&mut errors, "message", "must not be blank");
    } else if message_len > 5_000 {
        add_error(&mut errors, "message", "must be at most 5000 characters");
    }

    if errors.is_empty() {
        Ok(ContactMessage {
            name: name.to_owned(),
            email: email.to_owned(),
            message: message.to_owned(),
        })
    } else {
        Err(ContactValidationError { errors })
    }
}

fn add_error(
    errors: &mut BTreeMap<&'static str, Vec<&'static str>>,
    field: &'static str,
    message: &'static str,
) {
    errors.entry(field).or_default().push(message);
}

fn is_basic_valid_email(email: &str) -> bool {
    if email.len() > 254
        || email
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return false;
    }

    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };

    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }

    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return false;
    }

    if domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return false;
    }

    let mut labels = domain.split('.');
    if labels.clone().count() < 2 {
        return false;
    }

    labels.all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    })
}

#[cfg(test)]
mod tests {
    use super::{ContactRequest, validate_contact};

    #[test]
    fn trims_valid_contact_fields() {
        let message = validate_contact(ContactRequest {
            name: "  Ada Lovelace  ".to_owned(),
            email: "  ada@example.com  ".to_owned(),
            message: "  Hello from the site.  ".to_owned(),
        })
        .expect("valid contact should pass");

        assert_eq!(message.name, "Ada Lovelace");
        assert_eq!(message.email, "ada@example.com");
        assert_eq!(message.message, "Hello from the site.");
    }

    #[test]
    fn rejects_blank_name() {
        let error = validate_contact(ContactRequest {
            name: "   ".to_owned(),
            email: "ada@example.com".to_owned(),
            message: "Hello".to_owned(),
        })
        .expect_err("blank name should fail");

        assert!(error.errors.contains_key("name"));
    }

    #[test]
    fn rejects_name_over_120_chars() {
        let error = validate_contact(ContactRequest {
            name: "a".repeat(121),
            email: "ada@example.com".to_owned(),
            message: "Hello".to_owned(),
        })
        .expect_err("long name should fail");

        assert!(error.errors.contains_key("name"));
    }

    #[test]
    fn rejects_invalid_email_shapes() {
        for email in [
            "",
            "plain-address",
            "@example.com",
            "ada@",
            "ada@example",
            "ada@@example.com",
            "ada@example..com",
            "ada@-example.com",
            "ada@exa mple.com",
        ] {
            let error = validate_contact(ContactRequest {
                name: "Ada".to_owned(),
                email: email.to_owned(),
                message: "Hello".to_owned(),
            })
            .expect_err("invalid email should fail");

            assert!(error.errors.contains_key("email"), "{email}");
        }
    }

    #[test]
    fn rejects_blank_message() {
        let error = validate_contact(ContactRequest {
            name: "Ada".to_owned(),
            email: "ada@example.com".to_owned(),
            message: "   ".to_owned(),
        })
        .expect_err("blank message should fail");

        assert!(error.errors.contains_key("message"));
    }

    #[test]
    fn rejects_message_over_5000_chars() {
        let error = validate_contact(ContactRequest {
            name: "Ada".to_owned(),
            email: "ada@example.com".to_owned(),
            message: "a".repeat(5_001),
        })
        .expect_err("long message should fail");

        assert!(error.errors.contains_key("message"));
    }
}
