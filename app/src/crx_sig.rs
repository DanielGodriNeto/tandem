//! Checks the RSA signature of a CRX3 with the Windows CNG API. The public key arrives as DER
//! SubjectPublicKeyInfo; a small DER reader turns it into the blob CNG imports.

use std::ffi::c_void;

use windows::Win32::Security::Cryptography::{
    BCryptDestroyKey, BCryptImportKeyPair, BCryptVerifySignature, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE, BCRYPT_PKCS1_PADDING_INFO, BCRYPT_RSAPUBLIC_BLOB,
    BCRYPT_RSAPUBLIC_MAGIC, BCRYPT_RSA_ALG_HANDLE, BCRYPT_SHA256_ALGORITHM,
};

use crate::crx::{Crx3, KeyKind, Proof};

const SIGNED_DATA_PREFIX: &[u8] = b"CRX3 SignedData\0";
/// DER of the `rsaEncryption` object identifier (1.2.840.113549.1.1.1).
const RSA_OID: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01];
const BCRYPT_PAD_PKCS1: u32 = 2;
const MAX_KEY_BITS: usize = 16_384;

/// What the publisher signed: a fixed label, the signed header with its length, the archive.
pub fn signed_data(crx: &Crx3<'_>) -> Vec<u8> {
    let mut data = Vec::with_capacity(SIGNED_DATA_PREFIX.len() + 4 + crx.signed_header.len() + crx.zip.len());
    data.extend_from_slice(SIGNED_DATA_PREFIX);
    data.extend_from_slice(&(crx.signed_header.len() as u32).to_le_bytes());
    data.extend_from_slice(crx.signed_header);
    data.extend_from_slice(crx.zip);
    data
}

/// One DER element: its tag, its content and what follows it.
fn read_tlv(buf: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = buf.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (len, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        let bytes = rest.get(..count).filter(|_| (1..=4).contains(&count))?;
        (bytes.iter().fold(0usize, |len, b| (len << 8) | usize::from(*b)), &rest[count..])
    };
    let content = rest.get(..len)?;
    Some((tag, content, &rest[len..]))
}

fn expect(buf: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
    let (found, content, rest) = read_tlv(buf)?;
    (found == tag).then_some((content, rest))
}

fn unsigned(integer: &[u8]) -> &[u8] {
    let start = integer.iter().position(|b| *b != 0).unwrap_or(integer.len());
    &integer[start..]
}

/// Modulus and exponent (big-endian, no leading zeros) of an RSA SubjectPublicKeyInfo.
fn rsa_parts(spki: &[u8]) -> Option<(&[u8], &[u8])> {
    let (spki, _) = expect(spki, 0x30)?;
    let (algorithm, rest) = expect(spki, 0x30)?;
    let (oid, _) = expect(algorithm, 0x06)?;
    if oid != RSA_OID {
        return None;
    }
    let (bits, _) = expect(rest, 0x03)?;
    let (key, _) = expect(bits.strip_prefix(&[0])?, 0x30)?;
    let (modulus, rest) = expect(key, 0x02)?;
    let (exponent, _) = expect(rest, 0x02)?;
    let (modulus, exponent) = (unsigned(modulus), unsigned(exponent));
    (!modulus.is_empty() && !exponent.is_empty() && modulus.len() * 8 <= MAX_KEY_BITS).then_some((modulus, exponent))
}

/// The CNG `BCRYPT_RSAKEY_BLOB`: a header of six 32-bit words, then exponent and modulus.
fn rsa_blob(modulus: &[u8], exponent: &[u8]) -> Vec<u8> {
    let words = [BCRYPT_RSAPUBLIC_MAGIC.0, (modulus.len() * 8) as u32, exponent.len() as u32, modulus.len() as u32, 0, 0];
    let mut blob: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    blob.extend_from_slice(exponent);
    blob.extend_from_slice(modulus);
    blob
}

fn import_key(spki: &[u8]) -> Option<BCRYPT_KEY_HANDLE> {
    let (modulus, exponent) = rsa_parts(spki)?;
    let blob = rsa_blob(modulus, exponent);
    let mut key = BCRYPT_KEY_HANDLE::default();
    // SAFETY: `blob` is a valid RSA public blob; `key` receives a handle destroyed by the caller.
    let status = unsafe { BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPUBLIC_BLOB, &mut key, &blob, 0) };
    status.is_ok().then_some(key)
}

/// True when `signature` is a valid RSASSA-PKCS1-v1_5 SHA-256 signature of `data` by `spki`.
pub fn verify_rsa(spki: &[u8], data: &[u8], signature: &[u8]) -> bool {
    let (Some(key), Some(digest)) = (import_key(spki), crate::sha256::hash(data)) else { return false };
    let padding = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM };
    // SAFETY: the padding info and the slices live through the call; the key is destroyed once.
    let status = unsafe {
        let status = BCryptVerifySignature(key, Some(std::ptr::from_ref(&padding).cast::<c_void>()), &digest, signature, BCRYPT_FLAGS(BCRYPT_PAD_PKCS1));
        let _ = BCryptDestroyKey(key);
        status
    };
    status.is_ok()
}

/// Verifies the proof the extension id was derived from. Only RSA is supported: the Web Store
/// signs with RSA, and an ECDSA-only package is refused rather than trusted unchecked.
pub fn verify(crx: &Crx3<'_>, proof: &Proof) -> bool {
    proof.kind == KeyKind::Rsa && verify_rsa(&proof.public_key, &signed_data(crx), &proof.signature)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPKI: &str = "30820122300d06092a864886f70d01010105000382010f003082010a0282010100afbba73145ee4cef2a3a1bca3b9079985f58f840967a79994245af0832615c3d6403b3d7bec126eadf71d3ed666ad5663bc730148e202612e34532077f82dc07d8779eb940d3e3bde21c76e7ca4f34f4d5a164e499522ef7d4c1b5f7cb9af31c68f3b5c32d30984542800391ecde1c9ab8f4eff0696f28724c0f42b3e02d182ebb35dea4f145a356fbf800c7b3cd9ccf417adb7c6feac009653c1aa25dbb76fd5bff63751884debf110774ce89c07177612f5dea92595271e5c330c95ec46c457f09b2792bb1958a49a129649b85be5a08f384b074280f4fce8f43408937997862bfdd7144fc04972edc4e6efb17994ed6b0a00efb694fa4ea49f2d99f7ab7a50203010001";
    const SIGNATURE: &str = "2a519c0e0c9992b601e0a991bf30cccf40632709f13d5287133fdec8ee20f734ffe9bcd4946b5d7fa6f3ec3edf07e1a71d69adeba7ad44bc6b7ed5c666860a2cd00cb90c56835773e7cda8cef4d677f38e28d1deb5e6ae84f0128d42618f52aabe188d5e69be207b97750e932bd0f17255eda84de134cb27762d85e4baf67a94b6ee4303eb02552ffc61807d74c413fa6b8f273eccb329092a5189896da9e5c4f46796d34cf62ea06157896828c1a0078b56727910d9c3901c275c0cc131ec2be78007909161a81071fed55fbf8e22938827ea0a8291806707bb3fac9694daff57a44407c25b89a7d6e8e98243a590b0f97ad5d39d5b2e1b1d8825411b637eec";
    const MESSAGE: &[u8] = b"CRX3 SignedData\0test message";

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex")).collect()
    }

    #[test]
    fn the_key_is_read_from_its_der_form() {
        let spki = unhex(SPKI);
        let (modulus, exponent) = rsa_parts(&spki).expect("rsa key");
        assert_eq!(modulus.len(), 256);
        assert_eq!(exponent, [1, 0, 1]);
    }

    #[test]
    fn a_good_signature_verifies() {
        assert!(verify_rsa(&unhex(SPKI), MESSAGE, &unhex(SIGNATURE)));
    }

    #[test]
    fn a_changed_message_or_signature_fails() {
        let (spki, mut signature) = (unhex(SPKI), unhex(SIGNATURE));
        assert!(!verify_rsa(&spki, b"CRX3 SignedData\0test messagE", &signature));
        signature[10] ^= 1;
        assert!(!verify_rsa(&spki, MESSAGE, &signature));
        assert!(!verify_rsa(&spki, MESSAGE, &[]));
    }

    #[test]
    fn keys_that_are_not_rsa_or_are_cut_off_are_refused() {
        let mut spki = unhex(SPKI);
        assert!(!verify_rsa(&spki[..40], MESSAGE, &unhex(SIGNATURE)));
        assert!(!verify_rsa(b"", MESSAGE, &unhex(SIGNATURE)));
        spki[11] ^= 1;
        assert!(rsa_parts(&spki).is_none());
    }

    #[test]
    fn signed_data_holds_the_label_the_header_length_the_header_and_the_archive() {
        let crx = Crx3 { proofs: vec![], signed_header: b"HDR", crx_id: [0; 16], zip: b"ZIP" };
        assert_eq!(signed_data(&crx), b"CRX3 SignedData\0\x03\0\0\0HDRZIP");
    }
}
