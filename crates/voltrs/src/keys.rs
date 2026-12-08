//! Signed and encrypted cookies. One secret (`App::secret` or `VOLT_SECRET`) yields a signing key
//! (HMAC-SHA256) and a sealing key (ChaCha20-Poly1305) through HKDF, so the same secret is never used
//! twice for different purposes.

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::aead::{self, Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use ring::{hkdf, hmac};

use crate::error::{Error, Result};
use crate::log;

/// Shortest secret accepted, in bytes.
pub const MIN_SECRET: usize = 32;
const SALT: &[u8] = b"volt.rs cookie keys v1";

static KEYS: OnceLock<Option<Keys>> = OnceLock::new();

pub(crate) struct Keys {
    sign: hmac::Key,
    seal: LessSafeKey,
}

struct Len(usize);

impl hkdf::KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

impl Keys {
    fn derive(secret: &[u8]) -> Self {
        let prk = hkdf::Salt::new(hkdf::HKDF_SHA256, SALT).extract(secret);
        let expand = |info: &'static [u8], len: usize| {
            let mut out = vec![0u8; len];
            // Lengths are fixed and far below HKDF's limit, so expansion cannot fail.
            prk.expand(&[info], Len(len)).and_then(|okm| okm.fill(&mut out)).expect("hkdf expand");
            out
        };
        let sign = hmac::Key::new(hmac::HMAC_SHA256, &expand(b"sign", 32));
        let unbound = UnboundKey::new(&CHACHA20_POLY1305, &expand(b"seal", 32)).expect("chacha20 key length");
        Self { sign, seal: LessSafeKey::new(unbound) }
    }

    fn sign(&self, name: &str, value: &str, expires: u64) -> String {
        let payload = format!("{value}.{expires}");
        let tag = hmac::sign(&self.sign, signed_input(name, &payload).as_bytes());
        format!("{payload}.{}", URL_SAFE_NO_PAD.encode(tag.as_ref()))
    }

    fn verify(&self, name: &str, cookie: &str) -> Option<String> {
        let (payload, tag) = cookie.rsplit_once('.')?;
        let tag = URL_SAFE_NO_PAD.decode(tag).ok()?;
        hmac::verify(&self.sign, signed_input(name, payload).as_bytes(), &tag).ok()?;
        unexpired(payload)
    }

    fn seal(&self, name: &str, value: &str, expires: u64) -> Result<String> {
        let mut nonce = [0u8; aead::NONCE_LEN];
        SystemRandom::new().fill(&mut nonce).map_err(|_| Error::internal("no randomness for a cookie nonce"))?;
        let mut data = format!("{value}.{expires}").into_bytes();
        self.seal
            .seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(name.as_bytes()), &mut data)
            .map_err(|_| Error::internal("cannot encrypt cookie"))?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&data);
        Ok(URL_SAFE_NO_PAD.encode(out))
    }

    fn open(&self, name: &str, cookie: &str) -> Option<String> {
        let mut data = URL_SAFE_NO_PAD.decode(cookie).ok()?;
        if data.len() < aead::NONCE_LEN + CHACHA20_POLY1305.tag_len() {
            return None;
        }
        let mut rest = data.split_off(aead::NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(&data).ok()?;
        let plain = self.seal.open_in_place(nonce, Aad::from(name.as_bytes()), &mut rest).ok()?;
        unexpired(std::str::from_utf8(plain).ok()?)
    }
}

/// The name is part of what is signed, so a valid value cannot be replayed under another cookie name.
fn signed_input(name: &str, payload: &str) -> String {
    format!("{name}={payload}")
}

/// Splits `value.expires` and drops values past their expiry (0 = no expiry of its own).
fn unexpired(payload: &str) -> Option<String> {
    let (value, expires) = payload.rsplit_once('.')?;
    let expires: u64 = expires.parse().ok()?;
    (expires == 0 || expires > now()).then(|| value.to_owned())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

/// Unix time a cookie with this `Max-Age` stops being accepted, or 0 for a session cookie.
pub(crate) fn expiry(max_age: Option<i64>) -> u64 {
    match max_age {
        Some(age) if age > 0 => now().saturating_add(age as u64),
        Some(_) => 1,
        None => 0,
    }
}

/// Installs the secret; the first call wins. Fails for secrets shorter than [`MIN_SECRET`].
pub(crate) fn install(secret: &[u8]) -> Result<()> {
    if secret.len() < MIN_SECRET {
        return Err(Error::internal(format!("the cookie secret must be at least {MIN_SECRET} bytes")));
    }
    let _ = KEYS.set(Some(Keys::derive(secret)));
    Ok(())
}

/// The keys from `App::secret`, else `VOLT_SECRET`, else (in `volt dev` only) a random key for this process.
fn keys() -> Option<&'static Keys> {
    KEYS.get_or_init(|| {
        if let Some(secret) = std::env::var("VOLT_SECRET").ok().filter(|s| !s.is_empty()) {
            if secret.len() >= MIN_SECRET {
                return Some(Keys::derive(secret.as_bytes()));
            }
            log::error(&format!("VOLT_SECRET is shorter than {MIN_SECRET} bytes; signed cookies are disabled"));
            return None;
        }
        if crate::config::is_dev() {
            let mut secret = [0u8; MIN_SECRET];
            SystemRandom::new().fill(&mut secret).ok()?;
            log::warn("no VOLT_SECRET: signed cookies use a random key and end with this process");
            return Some(Keys::derive(&secret));
        }
        log::error("set VOLT_SECRET (32+ bytes) or App::secret to use signed and private cookies");
        None
    })
    .as_ref()
}

fn required() -> Result<&'static Keys> {
    keys().ok_or_else(|| Error::internal("no cookie secret: set VOLT_SECRET or App::secret"))
}

pub(crate) fn sign(name: &str, value: &str, expires: u64) -> Result<String> {
    Ok(required()?.sign(name, value, expires))
}

pub(crate) fn verify(name: &str, cookie: &str) -> Option<String> {
    keys()?.verify(name, cookie)
}

pub(crate) fn seal(name: &str, value: &str, expires: u64) -> Result<String> {
    required()?.seal(name, value, expires)
}

pub(crate) fn open(name: &str, cookie: &str) -> Option<String> {
    keys()?.open(name, cookie)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Keys {
        Keys::derive(&[7u8; 32])
    }

    #[test]
    fn signed_values_round_trip_and_reject_tampering() {
        let keys = keys();
        let cookie = keys.sign("session", "user.42", 0);
        assert_eq!(keys.verify("session", &cookie).as_deref(), Some("user.42"));
        assert_eq!(keys.verify("other", &cookie), None, "bound to the cookie name");
        let forged = cookie.replacen("42", "43", 1);
        assert_eq!(keys.verify("session", &forged), None);
        assert_eq!(Keys::derive(&[8u8; 32]).verify("session", &cookie), None);
    }

    #[test]
    fn sealed_values_are_hidden_and_authenticated() {
        let keys = keys();
        let cookie = keys.seal("cart", "secret items", 0).unwrap();
        assert!(!cookie.contains("secret"));
        assert_ne!(cookie, keys.seal("cart", "secret items", 0).unwrap(), "fresh nonce per value");
        assert_eq!(keys.open("cart", &cookie).as_deref(), Some("secret items"));
        assert_eq!(keys.open("basket", &cookie), None);
        let mut bytes = URL_SAFE_NO_PAD.decode(&cookie).unwrap();
        bytes[20] ^= 1;
        assert_eq!(keys.open("cart", &URL_SAFE_NO_PAD.encode(bytes)), None);
        assert_eq!(keys.open("cart", "short"), None);
    }

    #[test]
    fn expired_values_are_refused() {
        let keys = keys();
        assert_eq!(keys.verify("s", &keys.sign("s", "v", now() - 1)), None);
        assert_eq!(keys.verify("s", &keys.sign("s", "v", now() + 60)).as_deref(), Some("v"));
        assert_eq!(keys.open("s", &keys.seal("s", "v", now() - 1).unwrap()), None);
        assert_eq!(expiry(None), 0);
        assert!(expiry(Some(60)) > now());
    }
}
