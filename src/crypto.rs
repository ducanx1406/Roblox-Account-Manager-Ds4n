use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{GetLastError, LocalFree};
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobloxCookiesFile {
    #[serde(rename = "CookiesVersion")]
    pub cookies_version: String,
    #[serde(rename = "CookiesData")]
    pub cookies_data: String,
}

/// Encrypts arbitrary bytes with Windows DPAPI (CurrentUser scope).
pub fn dpapi_encrypt(plain: &[u8]) -> Result<Vec<u8>, String> {
    let mut dummy = [0u8; 1];
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: if plain.is_empty() {
            dummy.as_mut_ptr()
        } else {
            plain.as_ptr() as *mut u8
        },
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };

    // SAFETY: `in_blob` points to valid memory for the duration of the call;
    // `out_blob.pbData` is allocated by Windows and freed immediately via `LocalFree`.
    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            null(),
            null(),
            null_mut(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 {
        let code = unsafe { GetLastError() };
        return Err(format!("CryptProtectData failed (Win32 error {code})"));
    }

    // SAFETY: Windows guarantees `out_blob.pbData` is valid for `out_blob.cbData` bytes when `ok != 0`.
    let result = unsafe {
        let slice = if out_blob.cbData == 0 || out_blob.pbData.is_null() {
            &[]
        } else {
            std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize)
        };
        let vec = slice.to_vec();
        if !out_blob.pbData.is_null() {
            LocalFree(out_blob.pbData as *mut _);
        }
        vec
    };
    Ok(result)
}

/// Decrypts Windows DPAPI bytes encrypted under the current Windows user.
pub fn dpapi_decrypt(cipher: &[u8]) -> Result<Vec<u8>, String> {
    if cipher.is_empty() {
        return Err("Empty ciphertext".into());
    }
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };

    // SAFETY: `in_blob` points to `cipher` for the call; `out_blob.pbData` is freed via `LocalFree`.
    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            null_mut(),
            null(),
            null_mut(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 {
        let code = unsafe { GetLastError() };
        return Err(format!("CryptUnprotectData failed (Win32 error {code})"));
    }

    // SAFETY: `out_blob.pbData` is valid for `out_blob.cbData` bytes on success.
    let result = unsafe {
        let slice = if out_blob.cbData == 0 || out_blob.pbData.is_null() {
            &[]
        } else {
            std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize)
        };
        let vec = slice.to_vec();
        if !out_blob.pbData.is_null() {
            LocalFree(out_blob.pbData as *mut _);
        }
        vec
    };
    Ok(result)
}

/// Validates and normalizes a `.ROBLOSECURITY` cookie string.
pub fn clean_roblosecurity_token(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_matches('"');
    let stripped = trimmed
        .strip_prefix(".ROBLOSECURITY=")
        .unwrap_or(trimmed)
        .trim();
    if stripped.is_empty() {
        return Err("Cookie .ROBLOSECURITY trống".into());
    }
    if stripped
        .chars()
        .any(|c| c == ';' || c == '\t' || c == '\r' || c == '\n')
    {
        return Err("Cookie chứa ký tự điều khiển không hợp lệ".into());
    }
    Ok(stripped.to_string())
}

/// Extracts `.ROBLOSECURITY` value from Roblox's decrypted semicolon-separated Netscape cookie blob.
pub fn extract_roblosecurity_from_cookie_blob(cookie_blob: &str) -> Option<String> {
    for entry in cookie_blob.split(';') {
        let entry = entry.trim();
        let mut fields = entry.split('\t');
        // Netscape 7-column entry: domain, flag, path, secure, expiration, name, value
        if let (Some(_domain), Some(_flag), Some(_path), Some(_sec), Some(_exp), Some(name), Some(val)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) {
            if name.trim() == ".ROBLOSECURITY" {
                let clean = val.trim();
                if !clean.is_empty() {
                    return Some(clean.to_string());
                }
            }
        }
    }
    None
}

/// Parses `RobloxCookies.dat` JSON, decrypts `CookiesData` via DPAPI, and extracts `.ROBLOSECURITY`.
pub fn extract_roblosecurity_from_cookies_dat(json_text: &str) -> Result<String, String> {
    let parsed: RobloxCookiesFile = serde_json::from_str(json_text)
        .map_err(|e| format!("RobloxCookies.dat JSON lỗi: {e}"))?;
    let encrypted = BASE64
        .decode(parsed.cookies_data.trim())
        .map_err(|e| format!("CookiesData base64 lỗi: {e}"))?;
    let decrypted = dpapi_decrypt(&encrypted)?;
    let blob = String::from_utf8(decrypted)
        .map_err(|e| format!("CookiesData không phải UTF-8: {e}"))?;
    extract_roblosecurity_from_cookie_blob(&blob)
        .ok_or_else(|| "Chưa có phiên đăng nhập (.ROBLOSECURITY) trong RobloxCookies.dat".into())
}

/// Synthesizes a valid `RobloxCookies.dat` JSON file from a `.ROBLOSECURITY` token.
pub fn build_cookies_dat_from_roblosecurity(token: &str) -> Result<String, String> {
    let clean = clean_roblosecurity_token(token)?;
    let cookie_line =
        format!("#HttpOnly_.roblox.com\tTRUE\t/\tTRUE\t0\t.ROBLOSECURITY\t{clean}");
    let encrypted = dpapi_encrypt(cookie_line.as_bytes())?;
    let file = RobloxCookiesFile {
        cookies_version: "1".to_string(),
        cookies_data: BASE64.encode(encrypted),
    };
    serde_json::to_string(&file).map_err(|e| format!("Không thể tạo JSON RobloxCookies.dat: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip_preserves_utf8_and_binary_payloads() {
        let secret = b"Ds4n-Secret-Payload-\xE1\xBB\x87\x00\xFF";
        let encrypted = dpapi_encrypt(secret).expect("encrypt must succeed");
        assert_ne!(encrypted.as_slice(), secret);
        let decrypted = dpapi_decrypt(&encrypted).expect("decrypt must succeed");
        assert_eq!(decrypted.as_slice(), secret);
    }

    #[test]
    fn dpapi_handles_empty_slice() {
        let encrypted = dpapi_encrypt(b"").expect("empty encrypt");
        let decrypted = dpapi_decrypt(&encrypted).expect("empty decrypt");
        assert!(decrypted.is_empty());
    }

    #[test]
    fn dpapi_rejects_corrupted_ciphertext() {
        assert!(dpapi_decrypt(&[1, 2, 3, 4, 5]).is_err());
    }

    #[test]
    fn cookies_dat_roundtrip_synthesizes_and_extracts_roblosecurity() {
        let sample_token = "_|WARNING:-DO-NOT-SHARE-THIS.|_ABCDEF0123456789";
        let json =
            build_cookies_dat_from_roblosecurity(&format!("  .ROBLOSECURITY={sample_token}  "))
                .expect("build cookies dat");
        assert!(json.contains("CookiesVersion"));
        assert!(json.contains("CookiesData"));
        assert!(!json.contains(sample_token), "token must be DPAPI encrypted");

        let extracted = extract_roblosecurity_from_cookies_dat(&json).expect("extract token");
        assert_eq!(extracted, sample_token);
    }

    #[test]
    fn extract_roblosecurity_from_multi_cookie_netscape_blob() {
        let blob = "#HttpOnly_.roblox.com\tTRUE\t/\tFALSE\t0\tGuestData\tUserID=-123; #HttpOnly_.roblox.com\tTRUE\t/\tTRUE\t0\t.ROBLOSECURITY\t_|WARNING:-TEST|_XYZ999; #HttpOnly_.roblox.com\tTRUE\t/\tFALSE\t0\trbx-ip2\trbx-ip2";
        assert_eq!(
            extract_roblosecurity_from_cookie_blob(blob).as_deref(),
            Some("_|WARNING:-TEST|_XYZ999")
        );
    }

    #[test]
    fn clean_roblosecurity_rejects_empty_or_control_chars() {
        assert_eq!(
            clean_roblosecurity_token(" .ROBLOSECURITY=abc_123 ").unwrap(),
            "abc_123"
        );
        assert!(clean_roblosecurity_token("   ").is_err());
        assert!(clean_roblosecurity_token("tok;evil=1").is_err());
        assert!(clean_roblosecurity_token("tok\nevil").is_err());
    }
}
