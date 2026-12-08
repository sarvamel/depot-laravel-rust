use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::Greeting;

/// Print the greeting configured through `EVERYTHING_GREETING`.
#[command("everything:greet")]
pub async fn greet(
    /// An optional name to greet.
    #[arg(long)]
    name: Option<String>,
    greeting: Inject<Greeting>,
    console: &mut Console,
) -> laravel::Result<()> {
    let message = greeting.for_name(name.as_deref())?;

    console.line(message.as_str());

    Ok(())
}
