//! The CRX3 container Chrome Web Store extensions come in: header parsing and the extension id
//! derived from a public key. No I/O. The header is a protobuf (`CrxFileHeader`); only the three
//! fields we need are read, anything unexpected is an error.

/// Biggest header accepted; real ones are a few KB.
const MAX_HEADER: usize = 1 << 20;
const MAGIC: &[u8; 4] = b"Cr24";
const VERSION: u32 = 3;
const RSA_PROOF_FIELD: u32 = 2;
const ECDSA_PROOF_FIELD: u32 = 3;
const SIGNED_HEADER_FIELD: u32 = 10_000;
const CRX_ID_LEN: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum CrxError {
    NotCrx3,
    BadHeader,
    NoProof,
    WrongId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Rsa,
    Ecdsa,
}

/// One signer: its public key (DER, SubjectPublicKeyInfo) and its signature.
#[derive(Debug, PartialEq, Eq)]
pub struct Proof {
    pub kind: KeyKind,
    pub public_key: Vec<u8>,
    pub signature: Vec<u8>,
}

#[derive(Debug)]
pub struct Crx3<'a> {
    pub proofs: Vec<Proof>,
    /// The raw `SignedData` message; its length and bytes are part of what is signed.
    pub signed_header: &'a [u8],
    /// The extension id the publisher signed for (16 bytes).
    pub crx_id: [u8; CRX_ID_LEN],
    /// The zip archive that follows the header.
    pub zip: &'a [u8],
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *buf.get(*pos)?;
        *pos += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

/// The length-delimited fields of a protobuf message as (field number, bytes). Varint fields are
/// skipped; the other wire types are an error because none of our messages use them.
fn fields(buf: &[u8]) -> Option<Vec<(u32, &[u8])>> {
    let (mut pos, mut out) = (0, Vec::new());
    while pos < buf.len() {
        let tag = read_varint(buf, &mut pos)?;
        let number = u32::try_from(tag >> 3).ok()?;
        match tag & 7 {
            0 => {
                read_varint(buf, &mut pos)?;
            }
            2 => {
                let len = usize::try_from(read_varint(buf, &mut pos)?).ok()?;
                let end = pos.checked_add(len).filter(|end| *end <= buf.len())?;
                out.push((number, &buf[pos..end]));
                pos = end;
            }
            _ => return None,
        }
    }
    Some(out)
}

fn field<'a>(list: &[(u32, &'a [u8])], number: u32) -> Option<&'a [u8]> {
    list.iter().find(|(n, _)| *n == number).map(|(_, bytes)| *bytes)
}

fn parse_proof(kind: KeyKind, bytes: &[u8]) -> Option<Proof> {
    let list = fields(bytes)?;
    Some(Proof { kind, public_key: field(&list, 1)?.to_vec(), signature: field(&list, 2)?.to_vec() })
}

fn parse_proofs(header: &[(u32, &[u8])]) -> Option<Vec<Proof>> {
    header
        .iter()
        .filter_map(|(number, bytes)| match *number {
            RSA_PROOF_FIELD => Some(parse_proof(KeyKind::Rsa, bytes)),
            ECDSA_PROOF_FIELD => Some(parse_proof(KeyKind::Ecdsa, bytes)),
            _ => None,
        })
        .collect()
}

fn parse_crx_id(signed_header: &[u8]) -> Option<[u8; CRX_ID_LEN]> {
    field(&fields(signed_header)?, 1)?.try_into().ok()
}

/// Reads a CRX3 file. Does not check any signature or id: see `check_id` and `crx_sig`.
pub fn parse(bytes: &[u8]) -> Result<Crx3<'_>, CrxError> {
    if bytes.len() < 12 || &bytes[..4] != MAGIC || u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != VERSION {
        return Err(CrxError::NotCrx3);
    }
    let header_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let end = 12usize.checked_add(header_len).filter(|end| header_len <= MAX_HEADER && *end <= bytes.len()).ok_or(CrxError::BadHeader)?;
    let header = fields(&bytes[12..end]).ok_or(CrxError::BadHeader)?;
    let proofs = parse_proofs(&header).ok_or(CrxError::BadHeader)?;
    let signed_header = field(&header, SIGNED_HEADER_FIELD).ok_or(CrxError::BadHeader)?;
    let crx_id = parse_crx_id(signed_header).ok_or(CrxError::BadHeader)?;
    Ok(Crx3 { proofs, signed_header, crx_id, zip: &bytes[end..] })
}

/// The 16 id bytes of a public key: the start of its SHA-256.
fn id_bytes(public_key: &[u8]) -> Option<[u8; CRX_ID_LEN]> {
    crate::sha256::hash(public_key)?[..CRX_ID_LEN].try_into().ok()
}

/// Chrome's id text: each nibble of the 16 bytes as a letter from `a` to `p`.
fn id_text(bytes: &[u8; CRX_ID_LEN]) -> String {
    bytes.iter().flat_map(|b| [b >> 4, b & 15]).map(|n| char::from(b'a' + n)).collect()
}

/// The extension id of a public key (DER SubjectPublicKeyInfo).
pub fn extension_id(public_key: &[u8]) -> Option<String> {
    id_bytes(public_key).map(|bytes| id_text(&bytes))
}

/// True for the 32-letter `a`-`p` form of an extension id.
pub fn is_extension_id(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// The id the user asked for must be the signed id, and one of the signing keys must derive to
/// it. Returns that key's proof so the signature check uses the right key.
pub fn check_id<'a>(crx: &'a Crx3<'_>, wanted: &str) -> Result<&'a Proof, CrxError> {
    if !is_extension_id(wanted) || id_text(&crx.crx_id) != wanted {
        return Err(CrxError::WrongId);
    }
    let proof = crx.proofs.iter().find(|p| extension_id(&p.public_key).as_deref() == Some(wanted));
    proof.ok_or(if crx.proofs.is_empty() { CrxError::NoProof } else { CrxError::WrongId })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut n: usize) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let byte = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                out.push(byte);
                return out;
            }
            out.push(byte | 0x80);
        }
    }

    fn bytes_field(number: u32, data: &[u8]) -> Vec<u8> {
        let mut out = varint(((number as usize) << 3) | 2);
        out.extend(varint(data.len()));
        out.extend_from_slice(data);
        out
    }

    fn proof_msg(key: &[u8], signature: &[u8]) -> Vec<u8> {
        [bytes_field(1, key), bytes_field(2, signature)].concat()
    }

    fn crx_with(proof_kind_field: u32, key: &[u8], crx_id: &[u8], zip: &[u8]) -> Vec<u8> {
        let header = [bytes_field(proof_kind_field, &proof_msg(key, b"sig")), bytes_field(SIGNED_HEADER_FIELD, &bytes_field(1, crx_id))].concat();
        [MAGIC.as_slice(), &VERSION.to_le_bytes(), &(header.len() as u32).to_le_bytes(), &header, zip].concat()
    }

    const KEY: &[u8] = b"test-key";
    const KEY_ID: &str = "gckpihaehgepkpiokicpmgbmojmemdja";
    const KEY_ID_BYTES: [u8; 16] = [0x62, 0xaf, 0x87, 0x04, 0x76, 0x4f, 0xaf, 0x8e, 0xa8, 0x2f, 0xc6, 0x1c, 0xe9, 0xc4, 0xc3, 0x90];

    #[test]
    fn the_id_comes_from_the_start_of_the_key_hash() {
        assert_eq!(extension_id(KEY).as_deref(), Some(KEY_ID));
        assert!(is_extension_id(KEY_ID));
    }

    #[test]
    fn only_32_letters_a_to_p_are_an_id() {
        for bad in ["", "abc", "gckpihaehgepkpiokicpmgbmojmemdjq", "GCKPIHAEHGEPKPIOKICPMGBMOJMEMDJA", "gckpihaehgepkpiokicpmgbmojmemdja ", "../gckpihaehgepkpiokicpmgbmojme"] {
            assert!(!is_extension_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_well_formed_crx3_is_read() {
        let file = crx_with(RSA_PROOF_FIELD, KEY, &KEY_ID_BYTES, b"PK-zip");
        let crx = parse(&file).expect("parse");
        assert_eq!(crx.zip, b"PK-zip");
        assert_eq!(crx.crx_id, KEY_ID_BYTES);
        assert_eq!(crx.proofs.len(), 1);
        assert_eq!(crx.proofs[0].kind, KeyKind::Rsa);
        assert_eq!(crx.proofs[0].public_key, KEY);
        assert_eq!(crx.proofs[0].signature, b"sig");
    }

    #[test]
    fn the_signing_key_must_match_the_requested_and_signed_id() {
        let file = crx_with(RSA_PROOF_FIELD, KEY, &KEY_ID_BYTES, b"z");
        let crx = parse(&file).expect("parse");
        assert_eq!(check_id(&crx, KEY_ID).map(|p| p.public_key.clone()), Ok(KEY.to_vec()));
        assert_eq!(check_id(&crx, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").err(), Some(CrxError::WrongId));
        let other_key = crx_with(RSA_PROOF_FIELD, b"another key", &KEY_ID_BYTES, b"z");
        assert_eq!(check_id(&parse(&other_key).expect("parse"), KEY_ID).err(), Some(CrxError::WrongId));
    }

    #[test]
    fn a_signed_id_that_differs_from_the_request_is_refused() {
        let file = crx_with(RSA_PROOF_FIELD, KEY, &[1; 16], b"z");
        assert_eq!(check_id(&parse(&file).expect("parse"), KEY_ID).err(), Some(CrxError::WrongId));
    }

    #[test]
    fn files_that_are_not_crx3_are_refused() {
        assert_eq!(parse(b"").err(), Some(CrxError::NotCrx3));
        assert_eq!(parse(b"PK\x03\x04 plain zip data").err(), Some(CrxError::NotCrx3));
        let mut v2 = crx_with(RSA_PROOF_FIELD, KEY, &KEY_ID_BYTES, b"z");
        v2[4] = 2;
        assert_eq!(parse(&v2).err(), Some(CrxError::NotCrx3));
    }

    #[test]
    fn a_header_longer_than_the_file_or_the_limit_is_refused() {
        let mut file = crx_with(RSA_PROOF_FIELD, KEY, &KEY_ID_BYTES, b"z");
        file[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse(&file).err(), Some(CrxError::BadHeader));
        file[8..12].copy_from_slice(&1000u32.to_le_bytes());
        assert_eq!(parse(&file).err(), Some(CrxError::BadHeader));
    }

    #[test]
    fn a_header_without_a_signed_id_or_with_a_short_one_is_refused() {
        let header = bytes_field(RSA_PROOF_FIELD, &proof_msg(KEY, b"s"));
        let file = [MAGIC.as_slice(), &VERSION.to_le_bytes(), &(header.len() as u32).to_le_bytes(), &header].concat();
        assert_eq!(parse(&file).err(), Some(CrxError::BadHeader));
        let short = crx_with(RSA_PROOF_FIELD, KEY, &[1; 15], b"z");
        assert_eq!(parse(&short).err(), Some(CrxError::BadHeader));
    }

    #[test]
    fn truncated_protobuf_is_refused_not_a_panic() {
        let header = vec![0xd2, 0x00, 0x7f, 1, 2];
        let file = [MAGIC.as_slice(), &VERSION.to_le_bytes(), &(header.len() as u32).to_le_bytes(), &header].concat();
        assert_eq!(parse(&file).err(), Some(CrxError::BadHeader));
    }
}
