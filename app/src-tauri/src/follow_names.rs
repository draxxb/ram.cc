//! Public Follow suggestions. No account, vault or launch state is involved.
use ram_core::platform::HttpApi;
use ram_win::WinHttp;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static SEARCH_AFTER: Mutex<Option<Instant>> = Mutex::new(None);

fn valid(name: &str) -> bool {
    (3..=20).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

// A held key can turn a doubled letter into three or more. Generate
// every shorter run, keeping the other letters intact and trying the
// least destructive change first.
fn shorten_runs(name: &str) -> Vec<String> {
    let bytes = name.as_bytes();
    let mut out = Vec::new();
    let mut first = 0;
    while first < bytes.len() {
        let mut end = first + 1;
        while end < bytes.len() && bytes[first] == bytes[end] {
            end += 1;
        }
        if end - first >= 3 {
            for remove in 1..end - first {
                let mut candidate = name.to_owned();
                candidate.replace_range(first..first + remove, "");
                if valid(&candidate) {
                    out.push(candidate);
                }
            }
        }
        first = end;
    }
    out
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
    for candidate in shorten_runs(name) {
        add(candidate);
    }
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
            &format!("https://users.roblox.com/v1/users/search?keyword={name}&limit=100"),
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
    Ok(result)
}

// Optimal string alignment on ASCII usernames. A swapped pair counts as
// one edit, just like an insertion, deletion or substitution.
fn edits(typed: &str, candidate: &str) -> usize {
    let a = typed.as_bytes();
    let b = candidate.as_bytes();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut older = prev.clone();
    let mut row = prev.clone();
    for i in 1..=a.len() {
        row[0] = i;
        for j in 1..=b.len() {
            let replacement = usize::from(!a[i - 1].eq_ignore_ascii_case(&b[j - 1]));
            row[j] = (prev[j] + 1)
                .min(row[j - 1] + 1)
                .min(prev[j - 1] + replacement);
            if i > 1
                && j > 1
                && a[i - 1].eq_ignore_ascii_case(&b[j - 2])
                && a[i - 2].eq_ignore_ascii_case(&b[j - 1])
            {
                row[j] = row[j].min(older[j - 2] + 1);
            }
        }
        std::mem::swap(&mut older, &mut prev);
        std::mem::swap(&mut prev, &mut row);
    }
    prev[b.len()]
}

#[derive(Debug, serde::Serialize)]
pub struct Matches {
    names: Vec<String>,
    correction: Option<String>,
}

fn rank(typed: &str, mut names: Vec<String>, broad: bool) -> Matches {
    // Retain Roblox ordering for ties. Never auto-pick one of two people
    // at equal distance or change an exact match (including case).
    let runs = shorten_runs(&typed.to_ascii_lowercase());
    let key = |name: &str| {
        let distance = edits(typed, name);
        let shortened = runs.iter().any(|s| s.eq_ignore_ascii_case(name));
        // Never replace a real exact spelling. For a held key, prefer
        // the verified contraction that removes the fewest letters.
        let tier = if distance == 0 {
            0
        } else if shortened {
            1
        } else {
            2
        };
        (tier, distance)
    };
    names.sort_by_cached_key(|s| key(s));
    let limit = if typed.len() >= 9 { 2 } else { 1 };
    let close = |s: &str| {
        let (tier, distance) = key(s);
        tier < 2 || distance <= limit
    };
    if !broad {
        names.retain(|s| close(s));
    }
    let correction = names
        .first()
        .filter(|best| {
            typed.len() >= 5
                && key(best).0 != 0
                && close(best)
                && names.get(1).is_none_or(|second| key(second) > key(best))
        })
        .cloned();
    names.truncate(5);
    Matches { names, correction }
}

fn closest(http: &dyn HttpApi, typed: &str, search: bool) -> Result<Matches, String> {
    let typed = typed.trim().trim_start_matches('@').to_ascii_lowercase();
    if !valid(&typed) {
        return Ok(rank(&typed, vec![], false));
    }
    // The public people search may omit a closer username. Include
    // verified spelling variants in the magnifier results as well.
    let direct = lookup(http, &typed, false);
    if search {
        let mut names = direct.unwrap_or_default();
        match lookup(http, &typed, true) {
            Ok(more) => {
                for name in more {
                    if !names.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                        names.push(name);
                    }
                }
            }
            Err(e) if names.is_empty() => return Err(e),
            Err(_) => {}
        }
        return Ok(rank(&typed, names, true));
    }
    let mut matches = direct?;
    // A real name with a missing or unexpected letter may not be among
    // keyboard-neighbor variants. Search its prefix only on a miss, respecting
    // the separate public search cooldown. Never auto-fill on a failed lookup.
    if !search && matches.is_empty() && typed.len() >= 5 {
        let prefix = &typed[..(typed.len() / 2).max(3)];
        if let Ok(more) = lookup(http, prefix, true) {
            matches = more;
        }
    }
    Ok(rank(&typed, matches, search))
}

#[tauri::command]
pub async fn username_suggestions(name: String, search: bool) -> Result<Matches, String> {
    tauri::async_runtime::spawn_blocking(move || closest(&WinHttp::new(), &name, search))
        .await
        .map_err(|_| "Roblox lookup unavailable".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use ram_core::platform::{HttpResponse, NetError};
    #[test]
    fn closest_spelling_and_ties() {
        let names = |items: &[&str]| items.iter().map(|x| x.to_string()).collect();
        for typo in [
            "Lightkeepr",
            "Lightkweeper",
            "Ligthkeeper",
            "Lightkzeper",
            "Lghtkeepre",
        ] {
            let r = rank(
                typo,
                names(&["LightKnight", "LightKeeper", "Moonlight"]),
                false,
            );
            assert_eq!(r.correction.as_deref(), Some("LightKeeper"), "{typo}");
        }
        let r = rank("DrAxx", names(&["Draxz", "draxx", "drxx"]), true);
        assert_eq!(r.names[0], "draxx");
        assert!(r.correction.is_none());
        assert!(rank("draxx", names(&["draxz", "draxy"]), false)
            .correction
            .is_none());
        assert!(rank("drax", names(&["draxx"]), false).correction.is_none());
        assert!(rank("feigne", names(&["no_match"]), false).names.is_empty());
        assert!(rank("feigne", names(&["no_match"]), true)
            .correction
            .is_none());
        let many = rank(
            "builderman",
            names(&[
                "numbers",
                "unrelated",
                "builderman123",
                "abcdefgh",
                "builder",
                "buidlerman",
            ]),
            true,
        );
        assert_eq!(many.names[0], "buidlerman");
        assert_eq!(many.names.len(), 5);
    }

    #[test]
    #[ignore = "Tests a public correction without launching a client"]
    fn public_correction() {
        let r = closest(&WinHttp::new(), "buidlerman28163", false).unwrap();
        assert!(r
            .names
            .iter()
            .any(|s| s.eq_ignore_ascii_case("builderman28163")));
        eprintln!("Unique correction returned: {}", r.correction.is_some());
    }

    #[test]
    fn held_letters_preserve_exact_and_rank_nearest_run() {
        for count in 3..=10 {
            let typo = format!("m{}nRiver", "o".repeat(count));
            let names = vec!["monriver".to_owned(), "MoonRiver".to_owned()];
            for broad in [false, true] {
                let r = rank(&typo, names.clone(), broad);
                assert_eq!(r.correction.as_deref(), Some("MoonRiver"));
                assert_eq!(r.names[0], "MoonRiver");
            }
            let variants = spellings(&typo.to_ascii_lowercase());
            assert!(variants.iter().any(|s| s == "moonriver"));
            let mut exact = names;
            exact.push(typo.clone());
            let r = rank(&typo, exact, false);
            assert_eq!(r.names[0], typo);
            assert!(r.correction.is_none());
        }
        let r = rank("aaabbbr", vec!["aabbbr".into(), "aaabbr".into()], false);
        assert!(r.correction.is_none());
    }

    #[test]
    #[ignore = "Checks a public spelling and resolves its Follow user ID without launching"]
    fn public_held_key() {
        let name = std::env::var("RAM_TEST_PUBLIC_NAME").unwrap();
        let typo = std::env::var("RAM_TEST_PUBLIC_TYPO").unwrap();
        let http = WinHttp::new();
        for broad in [false, true] {
            let result = closest(&http, &typo, broad).unwrap();
            assert!(result.names[0].eq_ignore_ascii_case(&name));
            assert!(result.correction.unwrap().eq_ignore_ascii_case(&name));
        }
        assert!(ram_core::roblox_profile::resolve_username(&http, &name).unwrap() > 0);
    }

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
