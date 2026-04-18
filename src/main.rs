use atspi::{AccessibilityConnection, FocusEvents, events::focus::FocusEvent};
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connection = AccessibilityConnection::new().await?;

    connection.register_event::<FocusEvents>().await?;

    let mut events = connection.event_stream();

    while let Some(Ok(event)) = events.next().await {
        if let Ok(focus) = FocusEvent::try_from(event) {
            dbg!(&focus);
        }
    }

    Ok(())
}
