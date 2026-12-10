//! The one place the assistant calls a language model. Everything else in the assistant
//! works on text in, text out through `ask_model`, so a provider layer (local or remote)
//! replaces only the body of this function.
//!
//! No provider exists yet: until one is wired in here, the panel tells the user so and
//! nothing leaves the machine.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// No model is configured.
    NotConfigured,
    /// The provider answered with an error or not at all.
    Failed(String),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => f.write_str("Nenhum modelo de IA está configurado."),
            Self::Failed(why) => write!(f, "O modelo não respondeu: {why}"),
        }
    }
}

/// Sends `system` and `user` to the model and returns its text. Blocking; call it off the UI thread.
pub fn ask_model(_system: &str, _user: &str) -> Result<String, ModelError> {
    Err(ModelError::NotConfigured)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_provider_nothing_is_sent_and_the_user_is_told() {
        assert_eq!(ask_model("s", "u"), Err(ModelError::NotConfigured));
        assert!(ModelError::NotConfigured.to_string().contains("configurado"));
    }
}
