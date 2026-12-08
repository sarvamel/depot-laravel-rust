use laravel::config::Section;
use laravel::container::singleton;

use crate::EverythingConfig;
use crate::error::EmptyName;

/// The configured greeting, resolved from `EVERYTHING_GREETING`.
#[derive(Clone, Debug)]
pub struct Greeting {
    message: String,
}

impl Greeting {
    /// Build a greeting from a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The configured message, without a recipient.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Build the message for an optional recipient.
    ///
    /// A missing recipient returns the configured message. A recipient that is
    /// only whitespace returns [`EmptyName`].
    pub fn for_name(&self, name: Option<&str>) -> Result<String, EmptyName> {
        match name.map(str::trim) {
            Some("") => Err(EmptyName),
            Some(name) => Ok(format!("{}, {name}!", self.message)),
            None => Ok(self.message.clone()),
        }
    }
}

#[singleton]
async fn greeting(config: Section<EverythingConfig>) -> laravel::Result<Greeting> {
    Ok(Greeting::new(config.greeting.clone()))
}
