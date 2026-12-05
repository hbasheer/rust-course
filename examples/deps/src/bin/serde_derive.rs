use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")] // user_name <-> userName
struct User {
    id: u64,
    user_name: String,
    #[serde(default)] // missing in the input -> false
    is_admin: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    nickname: Option<String>,
    #[serde(rename = "e-mail")]
    email: String,
    #[serde(skip)] // never read or written
    session: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")] // internally tagged: {"type": "...", ...}
enum Event {
    SignedUp { user_id: u64 },
    Paid { user_id: u64, cents: u64 },
    LoggedOut,
}

fn main() -> Result<(), serde_json::Error> {
    let input = r#"{"id": 7, "userName": "ana", "e-mail": "ana@example.com"}"#;
    let user: User = serde_json::from_str(input)?;
    println!("{user:?}");
    println!("{}", serde_json::to_string(&user)?);
    println!("session skipped: {}", user.session.is_none());

    let events = vec![Event::SignedUp { user_id: 7 }, Event::Paid { user_id: 7, cents: 1299 }, Event::LoggedOut];
    println!("{}", serde_json::to_string(&events)?);
    let back: Vec<Event> = serde_json::from_str(r#"[{"type":"paid","user_id":1,"cents":5}]"#)?;
    println!("{back:?}");

    let bad = serde_json::from_str::<User>(r#"{"id": "seven"}"#);
    println!("error: {}", bad.unwrap_err());
    Ok(())
}
