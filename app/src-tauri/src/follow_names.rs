//! Public Follow suggestions. No account, vault or launch state is involved.
use ram_core::platform::HttpApi;
use ram_win::WinHttp;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static SEARCH_AFTER: Mutex<Option<Instant>> = Mutex::new(None);

fn valid(name: &str) -> bool {
    (3..=20).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

// Correct common typing slips with one public lookup per settled input.
// Keep the original first even when a typo also belongs to a real player.
fn spellings(name: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut add = |s: String| {
        if valid(&s) && !names.contains(&s) && names.len() < 80 {
            names.push(s)
        }
    };
    add(name.to_owned());
    for i in 1..name.len() {
        let mut bytes = name.as_bytes().to_vec();
        bytes.swap(i - 1, i);
        add(String::from_utf8(bytes).unwrap());
    }
    for (i, c) in name.char_indices() {
        let mut shorter = name.to_owned();
        shorter.remove(i);
        add(shorter);
        let mut repeated = name.to_owned();
        repeated.insert(i, c);
        add(repeated);
    }
    for (i, c) in name.char_indices() {
        for row in ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"] {
            if let Some(j) = row.find(c) {
                for k in [j.wrapping_sub(1), j + 1] {
                    if let Some(&near) = row.as_bytes().get(k) {
                        let mut other = name.to_owned();
                        other.replace_range(i..i + 1, &(near as char).to_string());
                        add(other);
                    }
                }
            }
        }
    }
    names
}

fn lookup(http: &dyn HttpApi, name: &str, search: bool) -> Result<Vec<String>, String> {
    let name = name.trim().trim_start_matches('@').to_ascii_lowercase();
    if !valid(&name) {
        return Ok(Vec::new());
    }
    let mut variants = Vec::new();
    let response = if search {
        let now = Instant::now();
        {
            let mut until = SEARCH_AFTER.lock().map_err(|_| "Search unavailable")?;
            if let Some(wait) = until.and_then(|end| end.checked_duration_since(now)) {
                return Err(format!("Search again in {}s.", wait.as_secs() + 1));
            }
            *until = Some(now + Duration::from_secs(2));
        }
        http.request(
            "GET",
            &format!("https://users.roblox.com/v1/users/search?keyword={name}&limit=10"),
            &[("Accept", "application/json")],
            None,
            5500,
        )
    } else {
        variants = spellings(&name);
        let body = serde_json::json!({"usernames":variants,"excludeBannedUsers":true}).to_string();
        http.request(
            "POST",
            "https://users.roblox.com/v1/usernames/users",
            &[
                ("Content-Type", "application/json"),
                ("Accept", "application/json"),
            ],
            Some(body.as_bytes()),
            5500,
        )
    }
    .map_err(|_| "Roblox lookup unavailable. You can still type the full username.")?;
    if search {
        let header = |key: &str| {
            response
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .and_then(|(_, v)| v.parse::<u64>().ok())
        };
        if response.status == 429 || header("x-ratelimit-remaining") == Some(0) {
            let seconds = response
                .retry_after
                .or_else(|| header("x-ratelimit-reset"))
                .unwrap_or(60)
                .clamp(1, 3600);
            if let Ok(mut until) = SEARCH_AFTER.lock() {
                *until = Some(Instant::now() + Duration::from_secs(seconds));
            }
        }
    }
    if response.status == 429 {
        return Err("Roblox is limiting requests. Try again shortly.".into());
    }
    if response.status != 200 {
        return Err("Roblox search unavailable.".into());
    }
    let data: serde_json::Value =
        serde_json::from_slice(&response.body).map_err(|_| "Unexpected Roblox response")?;
    let users = data["data"]
        .as_array()
        .ok_or("Unexpected Roblox response")?;
    let mut result: Vec<String> = Vec::new();
    for user in users {
        let Some(username) = user["name"].as_str().filter(|s| valid(s)) else {
            continue;
        };
        if user["id"].as_u64().is_none() || user["isBanned"] == true {
            continue;
        }
        if !search && !variants.iter().any(|s| s.eq_ignore_ascii_case(username)) {
            continue;
        }
        if !result.iter().any(|s| s.eq_ignore_ascii_case(username)) {
            result.push(username.to_owned())
        }
    }
    if !search {
        result.sort_by_key(|s| variants.iter().position(|v| v.eq_ignore_ascii_case(s)));
    }
    result.truncate(5);
    Ok(result)
}

#[tauri::command]
pub async fn username_suggestions(name: String, search: bool) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || lookup(&WinHttp::new(), &name, search))
        .await
        .map_err(|_| "Roblox lookup unavailable".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use ram_core::platform::{HttpResponse, NetError};
    struct Fake;
    impl HttpApi for Fake {
        fn request(
            &self,
            method: &str,
            url: &str,
            headers: &[(&str, &str)],
            body: Option<&[u8]>,
            _: u32,
        ) -> Result<HttpResponse, NetError> {
            assert!(headers
                .iter()
                .all(|(k, _)| matches!(*k, "Accept" | "Content-Type")));
            assert_eq!(method, "POST");
            assert_eq!(url, "https://users.roblox.com/v1/usernames/users");
            let json: serde_json::Value = serde_json::from_slice(body.unwrap()).unwrap();
            assert_eq!(json["usernames"][0], "buidlerman");
            assert!(json["usernames"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == "builderman"));
            Ok(HttpResponse{status:200,retry_after:None,headers:vec![],
                body:br#"{"data":[{"name":"Builderman","id":1,"displayName":"Other"},{"name":"buidlerman","id":2},{"name":"other","id":3}]}"#.to_vec()})
        }
    }
    #[test]
    fn only_confirmed_usernames_with_exact_first() {
        assert_eq!(
            lookup(&Fake, "@buidlerman", false).unwrap(),
            ["buidlerman", "Builderman"]
        );
        for bad in ["ab", "bad&query", "two words", "☃☃☃"] {
            assert!(lookup(&Fake, bad, false).unwrap().is_empty())
        }
        assert!(spellings("abcdefghij1234567890").len() <= 80);
        assert!(spellings("robloxx").contains(&"roblox".to_string()));
    }
    #[test]
    #[ignore = "Checks public username resolution without any local accounts"]
    fn public_typo() {
        let names = lookup(&WinHttp::new(), "buidlerman", false).unwrap();
        assert!(names.iter().any(|s| s.eq_ignore_ascii_case("builderman")));
    }
}
