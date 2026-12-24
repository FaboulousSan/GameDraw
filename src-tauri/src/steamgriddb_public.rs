//! Consultation d'une page de JAQUETTE PUBLIQUE SteamGridDB, à la demande
//! explicite de l'utilisateur. Aucun endpoint API, cookie ou clé contourné.
//! Un lien /grid/<id> peut exposer un og:image public; sinon import manuel.
use reqwest::Url;
use std::time::Duration;

fn valid_page(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|_| "Adresse SteamGridDB incorrecte.")?;
    let hostname = url.host_str().unwrap_or_default();
    if url.scheme() != "https" || !matches!(hostname, "www.steamgriddb.com" | "steamgriddb.com")
        || !url.username().is_empty() || url.password().is_some() || url.port().is_some()
        || url.query().is_some() || url.fragment().is_some() {
        return Err("Colle un lien public HTTPS du type https://www.steamgriddb.com/grid/123456.".into());
    }
    let segments: Vec<_> = url.path_segments().ok_or("Page SteamGridDB invalide.")?.collect();
    if segments.len() != 2 || segments[0] != "grid" || segments[1].is_empty()
        || segments[1].len() > 16 || !segments[1].bytes().all(|b| b.is_ascii_digit()) {
        return Err("Le lien doit pointer vers une jaquette /grid/NUMERO, pas vers une recherche ou la page d'un jeu.".into());
    }
    Ok(url)
}

fn attr(tag: &str, name: &str) -> Option<String> {
    // Parser petit et strict d'attributs HTML avec guillemets simples/doubles.
    let bytes = tag.as_bytes(); let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && !bytes[i].is_ascii_alphabetic() { i += 1; }
        let start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') { i += 1; }
        if i == start { i += 1; continue; }
        let key = &tag[start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
        if i >= bytes.len() || bytes[i] != b'=' { continue; }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
        if i >= bytes.len() || !(bytes[i] == b'\'' || bytes[i] == b'"') { continue; }
        let quote = bytes[i]; i += 1; let value_start = i;
        while i < bytes.len() && bytes[i] != quote { i += 1; }
        let value = &tag[value_start..i];
        if key.eq_ignore_ascii_case(name) { return Some(value.replace("&amp;", "&")); }
        if i < bytes.len() {i += 1;}
    }
    None
}

fn public_image_from_html(html: &str) -> Result<String, String> {
    // L'image doit être explicitement exposée par le HTML de la page publique.
    let lower = html.to_ascii_lowercase();
    for kind in ["og:image", "twitter:image"] {
        let mut pos = 0;
        while let Some(rel) = lower[pos..].find("<meta") {
            let start = pos + rel;
            let Some(end_rel) = lower[start..].find('>') else {break};
            let end = start + end_rel + 1;
            let tag = &html[start..end];
            let identifier = attr(tag, "property").or_else(|| attr(tag, "name"));
            if identifier.as_deref().is_some_and(|value| value.eq_ignore_ascii_case(kind)) {
                if let Some(link) = attr(tag, "content") {
                    if let Ok(url) = Url::parse(&link) {
                        let host = url.host_str().unwrap_or_default();
                        if url.scheme()=="https" && (host == "steamgriddb.com" || host.ends_with(".steamgriddb.com"))
                          && url.port().is_none() && url.username().is_empty() && url.password().is_none() {
                          return Ok(link);
                        }
                    }
                }
            }
            pos = end;
        }
    }
    Err("Cette page ne fournit pas de lien image public utilisable. Sur SteamGridDB : clic droit sur la jaquette → Copier l'adresse de l'image, ou enregistrer le fichier.".into())
}

/// Read only the current address of the isolated public browser, on explicit
/// request from main. No injected script, remote IPC, clipboard or DOM access.
#[tauri::command]
pub async fn steamgriddb_opened_grid_page(window: tauri::WebviewWindow) -> Result<String, String> {
    use tauri::Manager;
    if window.label() != "main" { return Err("Fenêtre principale requise.".into()); }
    let browser = window.app_handle().get_webview_window("steamgriddb-public")
        .ok_or("Ouvre d'abord les résultats SteamGridDB.")?;
    let url = browser.url().map_err(|_| "Adresse du site indisponible.")?;
    let page = valid_page(url.as_str())?;
    let id = page.path().strip_prefix("/grid/").unwrap_or_default();
    if id.starts_with('0') { return Err("Identifiant de jaquette incorrect.".into()); }
    Ok(page.to_string())
}

#[tauri::command]
pub async fn steamgriddb_public_grid_image(page_url: String) -> Result<String, String> {
    let url = valid_page(&page_url)?;
    let client = reqwest::Client::builder().https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .user_agent("GameDraw/1.0.7 (public artwork page; user initiated)")
        .build().map_err(|e| format!("Client SteamGridDB : {e}"))?;
    let mut response = client.get(url).send().await.map_err(|e| format!("Site SteamGridDB indisponible : {e}"))?;
    if !response.status().is_success() { return Err(format!("Page SteamGridDB inaccessible : HTTP {}.", response.status())); }
    const MAX_PAGE: usize = 512 * 1024;
    if response.content_length().is_some_and(|n| n > MAX_PAGE as u64) {return Err("Page publique trop volumineuse.".into());}
    let mut html = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| format!("Lecture de page interrompue : {e}"))? {
        if chunk.len() > MAX_PAGE.saturating_sub(html.len()) {return Err("Page publique trop volumineuse.".into());}
        html.extend_from_slice(&chunk);
    }
    let body = String::from_utf8(html).map_err(|_| "Page publique illisible.")?;
    public_image_from_html(&body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn restrict_page_to_public_grid() {
        assert!(valid_page("https://www.steamgriddb.com/grid/336984").is_ok());
        for url in ["http://www.steamgriddb.com/grid/3", "https://evil.com/grid/3", "https://steamgriddb.com.evil.org/grid/3", "https://www.steamgriddb.com/search/grids?term=Game", "https://www.steamgriddb.com/grid/../admin", "https://www.steamgriddb.com/grid/1?x=2", "https://a@www.steamgriddb.com/grid/3"] { assert!(valid_page(url).is_err(), "{url}"); }
    }
    #[test] fn extract_open_graph_without_api() {
        let html = r#"<html><meta content='https://cdn2.steamgriddb.com/file/abc.jpg?x=1&amp;y=2' property='og:image'></html>"#;
        assert_eq!(public_image_from_html(html).unwrap(), "https://cdn2.steamgriddb.com/file/abc.jpg?x=1&y=2");
        assert!(public_image_from_html("<meta property='og:image' content='https://evil.com/a.png'>").is_err());
        assert!(public_image_from_html("<html>No image</html>").is_err());
    }
}
