//! IGDB official API, personal app token provided in memory. No embedded secret.
use crate::RawgGame;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct Cover { image_id: Option<String> }
#[derive(Deserialize)]
struct Game { id: i64, name: String, cover: Option<Cover> }

fn credentials_valid(value: &str) -> bool {
    !value.is_empty() && value.len() <= 256 && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn query_body(query: &str) -> Result<String, String> {
    let query = query.trim();
    if query.is_empty() || query.chars().count() > 160 || query.chars().any(char::is_control) {
        return Err("IGDB : titre de recherche invalide / invalid search title.".into());
    }
    let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("search \"{}\"; fields name,cover.image_id; limit 12;", escaped))
}
fn cover_url(id: &str) -> Option<String> {
    if id.is_empty() || id.len() > 80 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') { return None; }
    Some(format!("https://images.igdb.com/igdb/image/upload/t_cover_big_2x/{}.jpg", id))
}
#[tauri::command]
pub async fn igdb_search(client_id: String, access_token: String, query: String) -> Result<Vec<RawgGame>, String> {
    let client_id = client_id.trim();
    let access_token = access_token.trim();
    if !credentials_valid(client_id) || !credentials_valid(access_token) { return Err("IGDB : Client ID ou jeton invalide / invalid Client ID or token.".into()); }
    let body = query_body(&query)?;
    let client = reqwest::Client::builder().timeout(Duration::from_secs(20)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_| "IGDB : client indisponible / client unavailable.")?;
    let mut response = client.post("https://api.igdb.com/v4/games").header("Client-ID", client_id).bearer_auth(access_token).header("Content-Type", "text/plain").body(body).send().await.map_err(|_| "IGDB : réseau ou délai dépassé / network or timeout.")?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err("IGDB : jeton refusé ou expiré / token rejected or expired.".into()),
        429 => return Err("IGDB : limite de requêtes, réessaie plus tard / rate limited, try later.".into()),
        _ => return Err("IGDB : service indisponible / service unavailable.".into()),
    }
    // Bound payload; never expose response body, headers, token or URL in errors.
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "IGDB : réponse interrompue / interrupted response.")? {
        if bytes.len().saturating_add(chunk.len()) > 256 * 1024 { return Err("IGDB : réponse trop grande / response too large.".into()); }
        bytes.extend_from_slice(&chunk);
    }
    let games: Vec<Game> = serde_json::from_slice(&bytes).map_err(|_| "IGDB : réponse invalide / invalid response.")?;
    Ok(games.into_iter().take(12).filter(|game| game.id > 0 && !game.name.trim().is_empty()).map(|game| RawgGame { id: game.id, nom: game.name, cover_url: game.cover.and_then(|c| c.image_id).and_then(|id| cover_url(&id)) }).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn query_escapes_quotes_and_backslashes() { assert_eq!(query_body("A\"B\\C").unwrap(), "search \"A\\\"B\\\\C\"; fields name,cover.image_id; limit 12;"); assert!(query_body("a\nb").is_err()); }
    #[test] fn image_url_uses_only_valid_identifier() { assert_eq!(cover_url("co123").unwrap(), "https://images.igdb.com/igdb/image/upload/t_cover_big_2x/co123.jpg"); assert!(cover_url("../bad").is_none()); }
    #[test] fn credentials_reject_header_injection() { assert!(credentials_valid("abc123")); assert!(!credentials_valid("Bearer abc")); assert!(!credentials_valid("abc\r\n")); }
}
