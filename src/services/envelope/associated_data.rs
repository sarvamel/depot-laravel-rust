pub(super) fn associated_data(key_id: u16, canonical: &str) -> Vec<u8> {
    let mut aad = Vec::with_capacity(CONTENT_AAD.len() + 2 + canonical.len());
    aad.extend_from_slice(CONTENT_AAD);
    aad.extend_from_slice(&key_id.to_le_bytes());
    aad.extend_from_slice(canonical.as_bytes());

    aad
}

const CONTENT_AAD: &[u8] = b"depot-record-v1";
