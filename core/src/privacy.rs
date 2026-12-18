//! Sensitive data (Settings › Permissions, and a lock on each agent):
//! - **Mask personal details before AI**: before a prompt goes to a model, email addresses, phone numbers, card and
//!   bank account numbers, ID numbers, passwords, keys, tokens and one-time codes in it are replaced by placeholders
//!   ([email], [phone], …). Prices, times and other numbers are left alone: a number is masked only when its shape
//!   (a valid card number, a phone number written as one) or the words before it (account, ID, password, code…) say
//!   what it is.
//! - **Blocked sources**: mail from senders, domains or words you list is never read, and screen time never counts
//!   the apps you list (src/screen.rs; mail is read by a connector).
//! - **No sensitive data** on an agent: it can't read screen time or anything a connector offers.

use regex::Regex;
use std::sync::OnceLock;

/// The apps screen time never counts unless you change the list: password managers and the like.
pub const DEFAULT_BLOCKED_APPS: [&str; 6] = ["1Password", "Bitwarden", "Keychain Access", "Passwords", "Dashlane", "LastPass"];
/// Mail never read unless you change the list: banks, health and government senders.
pub const DEFAULT_BLOCKED_SENDERS: [&str; 8] = ["bank", "ngân hàng", "hospital", "bệnh viện", "clinic", ".gov", "gov.vn", "tax"];

fn re(cell: &'static OnceLock<Regex>, p: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(p).unwrap())
}

/// Luhn's check, so a long number is masked as a card only when it really could be one.
fn luhn(digits: &str) -> bool {
    let ds: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = ds.iter().rev().enumerate().map(|(i, &d)| if i % 2 == 1 { let x = d * 2; if x > 9 { x - 9 } else { x } } else { d }).sum();
    !ds.is_empty() && sum % 10 == 0
}

/// Replace personal details in text sent to a model.
pub fn mask(text: &str) -> String {
    static EMAIL: OnceLock<Regex> = OnceLock::new();
    static SECRET_KV: OnceLock<Regex> = OnceLock::new();
    static TOKEN: OnceLock<Regex> = OnceLock::new();
    static CARD: OnceLock<Regex> = OnceLock::new();
    static IBAN: OnceLock<Regex> = OnceLock::new();
    static LABELLED: OnceLock<Regex> = OnceLock::new();
    static OTP: OnceLock<Regex> = OnceLock::new();
    static SSN: OnceLock<Regex> = OnceLock::new();
    static PHONE: OnceLock<Regex> = OnceLock::new();

    let mut t = text.to_string();
    // passwords, PINs and keys written as "label: value"
    t = re(&SECRET_KV, r"(?i)\b(password|passwd|mật khẩu|pin|passcode|api[ _-]?key|secret|token|access[ _-]?key)(\s*[:=]\s*)\S+").replace_all(&t, "$1$2[secret]").into_owned();
    // keys and tokens by their look: sk-…, ghp_…, AKIA…, xox…-, bot tokens 123456:ABC…
    t = re(&TOKEN, r"\b(sk-[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[abpr]-[A-Za-z0-9-]{10,}|\d{6,}:[A-Za-z0-9_-]{30,})\b").replace_all(&t, "[secret]").into_owned();
    t = re(&EMAIL, r"(?i)\b[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}\b").replace_all(&t, "[email]").into_owned();
    // one-time codes: a 4–8 digit number right after "code", "OTP", "mã"…
    t = re(&OTP, r"(?i)\b(otp|one[- ]time (?:code|password)|verification code|security code|mã (?:otp|xác (?:nhận|thực))|code)(\s*(?:is|:|là)?\s*)\d{4,8}\b").replace_all(&t, "$1$2[code]").into_owned();
    // account and ID numbers named as such
    t = re(&LABELLED, r"(?i)\b(account (?:no\.?|number)|acct\.? ?(?:no\.?)?|số tài khoản|stk|iban|swift|passport(?: no\.?| number)?|hộ chiếu|cccd|cmnd|căn cước|id (?:no\.?|number)|national id|ssn|tax (?:id|code)|mã số thuế)(\s*[:#]?\s*)[A-Z0-9][A-Z0-9 .-]{4,30}[A-Z0-9]").replace_all(&t, "$1$2[number]").into_owned();
    t = re(&SSN, r"\b\d{3}-\d{2}-\d{4}\b").replace_all(&t, "[number]").into_owned();
    t = re(&IBAN, r"\b[A-Z]{2}\d{2}(?: ?[A-Z0-9]{4}){3,7}(?: ?[A-Z0-9]{1,3})?\b").replace_all(&t, "[number]").into_owned();
    // card numbers: 13–19 digits in groups, or 15–16 in a row, that pass Luhn's check (a 13-digit time stamp doesn't count)
    t = re(&CARD, r"\b(?:\d{4}[ -]){2,4}\d{1,4}\b|\b\d{15,16}\b")
        .replace_all(&t, |c: &regex::Captures| {
            let digits: String = c[0].chars().filter(|x| x.is_ascii_digit()).collect();
            if (13..=19).contains(&digits.len()) && luhn(&digits) { "[card]".to_string() } else { c[0].to_string() }
        })
        .into_owned();
    // phone numbers written as phone numbers: +country…, or a 0… number in groups
    t = re(&PHONE, r"(?:\+\d{1,3}[ .-]?)?\(?\b0?\d{2,4}\)?[ .-]\d{3,4}[ .-]\d{3,4}\b|\+\d{9,14}\b").replace_all(&t, "[phone]").into_owned();
    t
}

/// Does this sender (name and address) match the blocked list? A listed word matches anywhere in it, a listed
/// address or domain matches the address.
pub fn sender_blocked(sender: &str, blocked: &[String]) -> bool {
    let s = sender.to_lowercase();
    blocked.iter().map(|b| b.trim().to_lowercase()).filter(|b| !b.is_empty()).any(|b| s.contains(&b))
}

/// Is this app on the blocked list (screen time never counts it)?
pub fn app_blocked(app: &str, blocked: &[String]) -> bool {
    let a = app.trim().to_lowercase();
    blocked.iter().any(|b| !b.trim().is_empty() && a == b.trim().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_details_are_masked() {
        let t = mask("Write to someone@example.com or call +84 912 345 678 / 028 3822 1234. Card 4111 1111 1111 1111, \
                      STK: 0071 0012 34567 at VCB. Password: hunter2. OTP 482913. API key sk-abcdefghijklmnopqrstuv. \
                      CCCD 079203001234. Bot 1234567890:AAFAKE-FAKE-FAKE-FAKE-FAKE-FAKE-FAKE");
        for gone in ["someone@example.com", "912 345 678", "3822 1234", "4111 1111 1111 1111", "0071 0012 34567", "hunter2", "482913", "sk-abc", "079203001234", "AAFAKE"] {
            assert!(!t.contains(gone), "{gone} still in: {t}");
        }
        for placeholder in ["[email]", "[phone]", "[card]", "[number]", "[secret]", "[code]"] {
            assert!(t.contains(placeholder), "{placeholder} missing: {t}");
        }
    }

    #[test]
    fn market_data_and_ordinary_numbers_stay() {
        // a market data row, funding, prices, dates and times: nothing personal, nothing changed
        let data = r#"[[1792141200000,"82272.31000000","82290.00000000","82250.10000000","82281.55000000","12.48211000",1792141499999,"1027115.98",1843]]
{"symbol":"BTCUSDT","lastFundingRate":"0.00006400","time":1792141248464}  BTC 82,272.31 · +0.03% · 2026-10-16 15:36 · 3 of 3 agents · 4/5 · order 1234"#;
        assert_eq!(mask(data), data);
    }

    #[test]
    fn blocked_lists_match_as_written() {
        let senders = vec!["bank".to_string(), "@hospital.example".to_string()];
        assert!(sender_blocked("My Bank <no-reply@mybank.example>", &senders));
        assert!(sender_blocked("Dr. An <an@hospital.example>", &senders));
        assert!(!sender_blocked("Shop <do-not-reply@shop.example>", &senders));
        let apps = vec!["1Password".to_string()];
        assert!(app_blocked("1password", &apps) && !app_blocked("Safari", &apps));
    }
}
