use crate::crypto;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const STORE_MAGIC: &[u8] = b"DS4N_RAM_V1\0";
static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn next_account_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("acc_{millis:x}_{seq:x}")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub password: String,
    pub user_id: Option<u64>,
    pub alias: String,
    pub description: String,
    pub group: String,
    pub cookies_dat_json: Option<String>,
    pub roblosecurity: Option<String>,
    pub saved_place_id: String,
    pub saved_job_id: String,
    pub last_used_unix: u64,
}

impl Account {
    pub fn new_credentials(username: &str, password: &str) -> Self {
        Self {
            id: next_account_id(),
            username: username.trim().to_string(),
            display_name: String::new(),
            password: password.to_string(),
            user_id: None,
            alias: String::new(),
            description: String::new(),
            group: "Default".to_string(),
            cookies_dat_json: None,
            roblosecurity: None,
            saved_place_id: String::new(),
            saved_job_id: String::new(),
            last_used_unix: now_unix_secs(),
        }
    }

    pub fn has_session(&self) -> bool {
        self.cookies_dat_json
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || self
                .roblosecurity
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
    }

    /// Returns a ready-to-write `RobloxCookies.dat` JSON string if the account holds a session.
    pub fn effective_cookies_dat(&self) -> Result<Option<String>, String> {
        if let Some(raw) = self.cookies_dat_json.as_deref() {
            if !raw.trim().is_empty() {
                // Verify it decrypts cleanly under current Windows user; otherwise regenerate from token if available.
                if crypto::extract_roblosecurity_from_cookies_dat(raw).is_ok() {
                    return Ok(Some(raw.to_string()));
                }
            }
        }
        if let Some(token) = self.roblosecurity.as_deref() {
            if !token.trim().is_empty() {
                return crypto::build_cookies_dat_from_roblosecurity(token).map(Some);
            }
        }
        Ok(None)
    }

    pub fn masked_username(&self, hide: bool) -> String {
        let base = if self.username.is_empty() {
            "(Chưa rõ tên)"
        } else {
            self.username.as_str()
        };
        if hide {
            let count = base.chars().count().max(6);
            "*".repeat(count)
        } else {
            base.to_string()
        }
    }

    /// Strips up to 3 leading digits + optional space used for RAM group sorting (e.g. "001 Blox Fruits" -> "Blox Fruits").
    pub fn display_group_title(&self) -> &str {
        let g = if self.group.trim().is_empty() {
            "Default"
        } else {
            self.group.as_str()
        };
        let digit_bytes = g
            .as_bytes()
            .iter()
            .take(3)
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digit_bytes > 0 && digit_bytes < g.len() {
            let rest = &g[digit_bytes..];
            let trimmed = rest.strip_prefix(' ').unwrap_or(rest);
            if !trimmed.is_empty() {
                return trimmed;
            }
        }
        g
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlaceTarget {
    pub place_id: Option<u64>,
    pub job_id: Option<String>,
    pub private_server_link_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentGame {
    pub place_id: u64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub custom_player_path: Option<String>,
    pub hide_usernames: bool,
    pub show_groups: bool,
    pub keep_on_top: bool,
    pub launch_delay_secs: u64,
    pub auto_fill_enabled: bool,
    pub auto_fill_delay_ms: u64,
    pub login_box_rel_x: f32,
    pub login_box_rel_y: f32,
    pub saved_place_id: String,
    pub saved_job_id: String,
    pub saved_follow_user: String,
    pub shuffle_job_id: bool,
    pub recent_games: Vec<RecentGame>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            custom_player_path: None,
            hide_usernames: false,
            show_groups: true,
            keep_on_top: false,
            launch_delay_secs: 4,
            auto_fill_enabled: true,
            auto_fill_delay_ms: 3500,
            login_box_rel_x: 0.50,
            login_box_rel_y: 0.41,
            saved_place_id: "2753915549".to_string(),
            saved_job_id: String::new(),
            saved_follow_user: String::new(),
            shuffle_job_id: false,
            recent_games: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn record_recent_game(&mut self, place_id: u64, name: &str) {
        self.recent_games.retain(|g| g.place_id != place_id);
        let label = if name.trim().is_empty() {
            format!("Place {place_id}")
        } else {
            name.trim().to_string()
        };
        self.recent_games.insert(
            0,
            RecentGame {
                place_id,
                name: label,
            },
        );
        if self.recent_games.len() > 8 {
            self.recent_games.truncate(8);
        }
    }

    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Serialize settings lỗi: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("Lưu settings lỗi: {e}"))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
}

impl AccountStore {
    pub fn save_encrypted(&self, path: &Path) -> Result<(), String> {
        let json =
            serde_json::to_vec(&self.accounts).map_err(|e| format!("Serialize lỗi: {e}"))?;
        let encrypted = crypto::dpapi_encrypt(&json)?;

        let mut payload = Vec::with_capacity(STORE_MAGIC.len() + encrypted.len());
        payload.extend_from_slice(STORE_MAGIC);
        payload.extend_from_slice(&encrypted);

        if path.exists() {
            // Only back up if current file has valid magic header so a corrupted file doesn't overwrite a good backup.
            if let Ok(existing) = std::fs::read(path) {
                if existing.starts_with(STORE_MAGIC) {
                    let bak = backup_path(path);
                    let _ = std::fs::write(bak, existing);
                }
            }
        }

        let tmp = path.with_extension("dat.tmp");
        std::fs::write(&tmp, &payload).map_err(|e| format!("Ghi file tạm lỗi: {e}"))?;
        std::fs::rename(&tmp, path).or_else(|_| {
            std::fs::write(path, &payload).map_err(|e| format!("Ghi accounts.dat lỗi: {e}"))
        })
    }

    pub fn load_encrypted(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        match Self::decode_file(path) {
            Ok(store) => Ok(store),
            Err(primary_err) => {
                let bak = backup_path(path);
                if bak.exists() {
                    if let Ok(recovered) = Self::decode_file(&bak) {
                        return Ok(recovered);
                    }
                }
                Err(primary_err)
            }
        }
    }

    fn decode_file(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read(path).map_err(|e| format!("Đọc {:?} lỗi: {e}", path))?;
        if !raw.starts_with(STORE_MAGIC) {
            return Err("Header file accounts.dat không hợp lệ".into());
        }
        let cipher = &raw[STORE_MAGIC.len()..];
        let plain = crypto::dpapi_decrypt(cipher)?;
        let accounts: Vec<Account> =
            serde_json::from_slice(&plain).map_err(|e| format!("JSON accounts lỗi: {e}"))?;
        Ok(Self { accounts })
    }
}

fn backup_path(path: &Path) -> std::path::PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".bak");
    std::path::PathBuf::from(os)
}

/// Parses multiline `username:password` or `username|password`, keeping extra `:` inside passwords intact.
pub fn parse_bulk_credentials(input: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for raw_line in input.lines() {
        let line = raw_line.trim_matches(['\r', '\n']);
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let split = line.find([':', '|']).map(|i| (&line[..i], &line[i + 1..]));
        if let Some((user, pass)) = split {
            let u = user.trim();
            let p = pass.trim();
            if !u.is_empty() && !p.is_empty() {
                out.push((u.to_string(), p.to_string()));
            }
        }
    }
    out
}

fn extract_query_param<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let end = rest
        .find(['&', '#', ' ', '"', '\''])
        .unwrap_or(rest.len());
    let val = &rest[..end];
    if val.is_empty() {
        None
    } else {
        Some(val)
    }
}

fn extract_place_id_from_text(text: &str) -> Option<u64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(id) = t.parse::<u64>() {
        return Some(id);
    }
    if let Some(pid) = extract_query_param(t, "placeId").and_then(|v| v.parse::<u64>().ok()) {
        return Some(pid);
    }
    if let Some(idx) = t.find("/games/") {
        let after = &t[idx + "/games/".len()..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(id) = digits.parse::<u64>() {
            return Some(id);
        }
    }
    None
}

/// Extracts `place_id`, `job_id`, and `private_server_link_code` from raw IDs, URLs, or `VIP:<code>`.
pub fn parse_place_and_job(place_input: &str, job_input: &str) -> PlaceTarget {
    let place_id = extract_place_id_from_text(place_input)
        .or_else(|| extract_place_id_from_text(job_input));

    let mut private_server_link_code = extract_query_param(place_input, "privateServerLinkCode")
        .or_else(|| extract_query_param(job_input, "privateServerLinkCode"))
        .or_else(|| extract_query_param(place_input, "linkCode"))
        .or_else(|| extract_query_param(job_input, "linkCode"))
        .map(|s| s.to_string());

    let j = job_input.trim();
    let mut job_id = None;
    if let Some(vip) = j.strip_prefix("VIP:").or_else(|| j.strip_prefix("vip:")) {
        let code = vip.trim();
        if !code.is_empty() {
            private_server_link_code = Some(code.to_string());
        }
    } else if private_server_link_code.is_none() {
        if let Some(gid) = extract_query_param(j, "gameInstanceId")
            .or_else(|| extract_query_param(place_input, "gameInstanceId"))
        {
            job_id = Some(gid.to_string());
        } else if !j.is_empty() && !j.contains("http://") && !j.contains("https://") {
            job_id = Some(j.to_string());
        }
    }

    PlaceTarget {
        place_id,
        job_id,
        private_server_link_code,
    }
}

/// Builds the CLI argument passed directly to `RobloxPlayerBeta.exe` (no web browser or assetgame.roblox.com needed!).
pub fn build_roblox_launch_arg(target: Option<&PlaceTarget>) -> String {
    let Some(t) = target else {
        return "-app".to_string();
    };
    let Some(place_id) = t.place_id else {
        return "-app".to_string();
    };
    if let Some(code) = t.private_server_link_code.as_deref() {
        if !code.is_empty() {
            return format!("roblox://experiences/start?placeId={place_id}&linkCode={code}");
        }
    }
    if let Some(job) = t.job_id.as_deref() {
        if !job.is_empty() {
            return format!(
                "roblox://experiences/start?placeId={place_id}&gameInstanceId={job}"
            );
        }
    }
    format!("roblox://experiences/start?placeId={place_id}")
}

pub fn build_follow_launch_arg(
    target_user_id: u64,
    presence_place_id: Option<u64>,
    presence_job_id: Option<&str>,
) -> String {
    if let Some(pid) = presence_place_id {
        if let Some(jid) = presence_job_id.filter(|s| !s.trim().is_empty()) {
            return format!("roblox://experiences/start?placeId={pid}&gameInstanceId={jid}");
        }
        return format!("roblox://experiences/start?placeId={pid}");
    }
    format!("roblox://experiences/start?userId={target_user_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bulk_credentials_preserves_colons_in_passwords_and_crlf() {
        let raw = "\r\n# comment line\r\nacc_one:pass:with:colons!\r\nacc_two|pipe_pass\r\nacc_three|pipe:with:colon\r\ninvalid_line\r\n:empty_user\r\nempty_pass:\r\n";
        let parsed = parse_bulk_credentials(raw);
        assert_eq!(
            parsed,
            vec![
                ("acc_one".to_string(), "pass:with:colons!".to_string()),
                ("acc_two".to_string(), "pipe_pass".to_string()),
                ("acc_three".to_string(), "pipe:with:colon".to_string()),
            ]
        );
    }

    #[test]
    fn parse_place_and_job_extracts_from_raw_ids_urls_and_vip_links() {
        let t1 = parse_place_and_job("2753915549", "7ebb7d45-4870-45c0-aa93-aa8fba27ba99");
        assert_eq!(t1.place_id, Some(2753915549));
        assert_eq!(
            t1.job_id.as_deref(),
            Some("7ebb7d45-4870-45c0-aa93-aa8fba27ba99")
        );
        assert_eq!(t1.private_server_link_code, None);

        let t2 = parse_place_and_job(
            "https://www.roblox.com/games/2753915549/Blox-Fruits?privateServerLinkCode=9876543210123456",
            "",
        );
        assert_eq!(t2.place_id, Some(2753915549));
        assert_eq!(
            t2.private_server_link_code.as_deref(),
            Some("9876543210123456")
        );

        let t3 = parse_place_and_job("2753915549", "VIP:my_link_code_123");
        assert_eq!(t3.place_id, Some(2753915549));
        assert_eq!(
            t3.private_server_link_code.as_deref(),
            Some("my_link_code_123")
        );
    }

    #[test]
    fn build_roblox_launch_arg_handles_app_public_job_and_vip() {
        assert_eq!(build_roblox_launch_arg(None), "-app");
        let empty = PlaceTarget::default();
        assert_eq!(build_roblox_launch_arg(Some(&empty)), "-app");

        let pub_game = parse_place_and_job("2753915549", "job-uuid-1");
        assert_eq!(
            build_roblox_launch_arg(Some(&pub_game)),
            "roblox://experiences/start?placeId=2753915549&gameInstanceId=job-uuid-1"
        );

        let vip_game = parse_place_and_job("2753915549", "VIP:code99");
        assert_eq!(
            build_roblox_launch_arg(Some(&vip_game)),
            "roblox://experiences/start?placeId=2753915549&linkCode=code99"
        );
    }

    #[test]
    fn account_group_title_strips_numeric_sort_prefix_like_ram() {
        let mut acc = Account::new_credentials("ds4n_alt1", "secret");
        acc.group = "001 Blox Fruits".to_string();
        assert_eq!(acc.display_group_title(), "Blox Fruits");
        assert_eq!(acc.masked_username(false), "ds4n_alt1");
        assert_eq!(acc.masked_username(true), "*********");
    }

    #[test]
    fn account_store_encrypts_at_rest_and_recovers_from_backup() {
        let dir = std::env::temp_dir().join(format!("ram_ds4n_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store_path = dir.join("accounts.dat");

        let mut acc = Account::new_credentials("vn_player_01", "SuperSecret123!");
        acc.alias = "Main Farm".to_string();
        acc.roblosecurity = Some("sample_saved_cookie_123".to_string());

        let store = AccountStore {
            accounts: vec![acc],
        };
        store.save_encrypted(&store_path).expect("save encrypted");

        let raw_bytes = std::fs::read(&store_path).unwrap();
        let raw_lossy = String::from_utf8_lossy(&raw_bytes);
        assert!(
            !raw_lossy.contains("SuperSecret123!"),
            "password leaked in plaintext!"
        );
        assert!(
            !raw_lossy.contains("sample_saved_cookie_123"),
            "cookie leaked in plaintext!"
        );

        let loaded = AccountStore::load_encrypted(&store_path).expect("load encrypted");
        assert_eq!(loaded.accounts.len(), 1);
        assert_eq!(loaded.accounts[0].username, "vn_player_01");
        assert_eq!(loaded.accounts[0].password, "SuperSecret123!");
        assert!(loaded.accounts[0].has_session());
        let synth = loaded.accounts[0]
            .effective_cookies_dat()
            .expect("synth ok")
            .expect("some json");
        assert_eq!(
            crypto::extract_roblosecurity_from_cookies_dat(&synth).unwrap(),
            "sample_saved_cookie_123"
        );

        // Save second time to generate .bak, then corrupt primary and verify backup recovery
        store
            .save_encrypted(&store_path)
            .expect("save second time");
        std::fs::write(&store_path, b"CORRUPTED_DATA").unwrap();
        let recovered = AccountStore::load_encrypted(&store_path).expect("recover from .bak");
        assert_eq!(recovered.accounts.len(), 1);
        assert_eq!(recovered.accounts[0].alias, "Main Farm");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_games_mru_dedupes_and_caps_at_eight() {
        let mut s = AppSettings::default();
        for i in 1..=10 {
            s.record_recent_game(1000 + i, &format!("Game {i}"));
        }
        assert_eq!(s.recent_games.len(), 8);
        assert_eq!(s.recent_games[0].place_id, 1010);

        s.record_recent_game(1005, "Game 5 Updated");
        assert_eq!(s.recent_games.len(), 8);
        assert_eq!(s.recent_games[0].place_id, 1005);
        assert_eq!(s.recent_games[0].name, "Game 5 Updated");
    }

    #[test]
    fn build_follow_launch_arg_prefers_exact_presence_and_falls_back_to_userid() {
        assert_eq!(
            build_follow_launch_arg(999, Some(2753915549), Some("job-abc")),
            "roblox://experiences/start?placeId=2753915549&gameInstanceId=job-abc"
        );
        assert_eq!(
            build_follow_launch_arg(999, None, None),
            "roblox://experiences/start?userId=999"
        );
    }
}
