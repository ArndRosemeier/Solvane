//! The Mixamo clip library as the game ships it: one encrypted file,
//! `assets/mixamo/clips.pack`, opened in memory when the player is built.
//!
//! Adobe's Mixamo terms let a game use the clips but not hand them out as
//! files. So the library (Actors' clip library: `index.json` and one `.bin`
//! per clip) is never in the repo or on disk in the open: `pack_clips` seals
//! it, [`open`] decrypts it into an Actors [`MemSource`]. The key is in this
//! file, so this keeps the raw clips out of reach of anyone browsing the
//! files; it is not a lock against someone reading the source.
//!
//! Layout: `SOLVCLIP`, a format byte, a 12 byte nonce, then the sealed
//! (ChaCha20-Poly1305) body: a u32 file count and per file a u16 path length,
//! the path (`/`-separated, as in the library), a u32 length and the bytes,
//! all little-endian. A damaged or altered pack fails to open with an error.

use actors_core::MemSource;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305};
use std::path::Path;

/// Where the pack is, under the repo's `assets/`.
pub const PACK: &str = "mixamo/clips.pack";
/// The library's index inside the pack.
pub const INDEX: &str = "index.json";

const MAGIC: &[u8; 8] = b"SOLVCLIP";
const FORMAT: u8 = 1;
const KEY: [u8; 32] = *b"solvane/mixamo/clip-library/v1:k";

fn key() -> LessSafeKey {
    LessSafeKey::new(UnboundKey::new(&CHACHA20_POLY1305, &KEY).expect("a 32 byte key"))
}

/// Seals `files` (path, bytes) into a pack. The same files give the same
/// pack (the nonce comes from their contents), so a rebuild without changes
/// changes nothing in git.
pub fn seal(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    body.extend((files.len() as u32).to_le_bytes());
    for (path, data) in files {
        let p = path.as_bytes();
        let plen = u16::try_from(p.len()).map_err(|_| format!("{path}: path too long"))?;
        let dlen = u32::try_from(data.len()).map_err(|_| format!("{path}: file too big"))?;
        body.extend(plen.to_le_bytes());
        body.extend(p);
        body.extend(dlen.to_le_bytes());
        body.extend(data);
    }
    let digest = ring::digest::digest(&ring::digest::SHA256, &body);
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&digest.as_ref()[..12]);
    key()
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(MAGIC),
            &mut body,
        )
        .map_err(|_| "sealing the clip pack failed".to_string())?;
    let mut out = Vec::with_capacity(body.len() + 21);
    out.extend(MAGIC);
    out.push(FORMAT);
    out.extend(nonce);
    out.extend(body);
    Ok(out)
}

/// Opens a pack into its files.
pub fn open_files(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    if bytes.len() < 21 || &bytes[..8] != MAGIC {
        return Err("not a Solvane clip pack".into());
    }
    if bytes[8] != FORMAT {
        return Err(format!(
            "clip pack format {} (this game reads {FORMAT})",
            bytes[8]
        ));
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&bytes[9..21]);
    let mut body = bytes[21..].to_vec();
    let plain = key()
        .open_in_place(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(MAGIC),
            &mut body,
        )
        .map_err(|_| "the clip pack is damaged (it does not decrypt)".to_string())?;
    let mut at = 0usize;
    let mut take = |n: usize| -> Result<&[u8], String> {
        let s = plain.get(at..at + n).ok_or("the clip pack is cut short")?;
        at += n;
        Ok(s)
    };
    let count = u32::from_le_bytes(take(4)?.try_into().unwrap());
    let mut files = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let plen = u16::from_le_bytes(take(2)?.try_into().unwrap()) as usize;
        let path = String::from_utf8(take(plen)?.to_vec())
            .map_err(|_| "a path in the clip pack is not UTF-8")?;
        let dlen = u32::from_le_bytes(take(4)?.try_into().unwrap()) as usize;
        files.push((path, take(dlen)?.to_vec()));
    }
    Ok(files)
}

/// Opens the pack at `path` into memory, ready for
/// `ClipLibraryClips::load(source, INDEX)`.
pub fn open(path: &Path) -> Result<MemSource, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut source = MemSource::new();
    for (p, data) in open_files(&bytes).map_err(|e| format!("{}: {e}", path.display()))? {
        source.insert(p, data);
    }
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_opens_to_what_was_sealed_and_refuses_damage() {
        let files = vec![
            ("index.json".to_string(), b"{\"clips\":[]}".to_vec()),
            ("clips/a.bin".to_string(), vec![1, 2, 3, 4, 5]),
        ];
        let pack = seal(&files).unwrap();
        assert_eq!(seal(&files).unwrap(), pack, "same files, same pack");
        assert!(
            !pack.windows(5).any(|w| w == [1, 2, 3, 4, 5]),
            "the bytes are not in the open"
        );
        assert_eq!(open_files(&pack).unwrap(), files);
        let mut bad = pack.clone();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        assert!(open_files(&bad).is_err());
    }
}
