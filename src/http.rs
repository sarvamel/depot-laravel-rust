use laravel::container::Inject;
use laravel::prelude::*;
use laravel::view::View;

use crate::Greeting;

/// Query string for the package's greeting page.
#[laravel::query]
pub struct GreetQuery {
    /// An optional name to greet.
    pub name: Option<String>,
}

/// Render the configured greeting.
pub async fn greet(Query(query): Query<GreetQuery>, greeting: Inject<Greeting>) -> laravel::Result<View> {
    let message = greeting.for_name(query.name.as_deref())?;

    Ok(view("everything::greeting", data! { greeting => message }))
}

/// Render the greeting for a name in the path.
pub async fn greet_name(Params(name): Params<String>, greeting: Inject<Greeting>) -> laravel::Result<View> {
    let message = greeting.for_name(Some(&name))?;

    Ok(view("everything::greeting", data! { greeting => message }))
}
