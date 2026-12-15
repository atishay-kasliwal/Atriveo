//! Authenticated streaming encryption for attachment files (ADR 0004).
//!
//! XChaCha20-Poly1305 in the STREAM construction (Hoang, Reyhanitabar,
//! Rogaway and Vizár 2015) with a 32-bit big-endian chunk counter and a
//! last-chunk flag in the nonce, via RustCrypto's `aead-stream`.
//!
//! File format, version 1:
//!
//! | Bytes | Field |
//! |---|---|
//! | 8 | magic `ATRVBLB\0` |
//! | 1 | format version (1) |
//! | 19 | random nonce prefix |
//! | ... | chunks: each `CHUNK_LEN` plaintext bytes + 16-byte tag; the last chunk is shorter than a full chunk (possibly empty plaintext) |
//!
//! The 28-byte header and the caller's context (for example the blob ID) are
//! authenticated as associated data on every chunk, so a chunk cannot be
//! moved into another blob. Truncation at any point, reordering, extra
//! trailing bytes and bit flips are all detected.

use super::keys::SecretKey;
use super::{Result, StorageError};
use aead_stream::{DecryptorBE32, EncryptorBE32};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305};
use std::io::{Read, Write};
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"ATRVBLB\0";
const VERSION: u8 = 1;
const NONCE_PREFIX_LEN: usize = 19;
pub const HEADER_LEN: usize = MAGIC.len() + 1 + NONCE_PREFIX_LEN;
pub const CHUNK_LEN: usize = 64 * 1024;
const TAG_LEN: usize = 16;

fn associated_data(header: &[u8; HEADER_LEN], context: &[u8]) -> Vec<u8> {
    let mut data = Vec::with_capacity(HEADER_LEN + 8 + context.len());
    data.extend_from_slice(header);
    data.extend_from_slice(&(context.len() as u64).to_be_bytes());
    data.extend_from_slice(context);
    data
}

/// Read until `buffer` is full or the input ends; returns bytes read.
fn read_full(input: &mut impl Read, buffer: &mut [u8]) -> Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match input.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(filled)
}

/// Encrypt everything from `input` into `output`. `context` binds the
/// ciphertext to its owner (for example the blob ID) and must match on decrypt.
/// Returns the number of plaintext bytes encrypted.
pub fn encrypt(
    key: &SecretKey,
    context: &[u8],
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<u64> {
    let mut prefix = [0u8; NONCE_PREFIX_LEN];
    getrandom::fill(&mut prefix).map_err(|_| StorageError::Random)?;
    let mut header = [0u8; HEADER_LEN];
    header[..MAGIC.len()].copy_from_slice(MAGIC);
    header[MAGIC.len()] = VERSION;
    header[MAGIC.len() + 1..].copy_from_slice(&prefix);
    output.write_all(&header)?;

    let aad = associated_data(&header, context);
    let cipher = XChaCha20Poly1305::new(key.expose().into());
    let mut encryptor = EncryptorBE32::from_aead(cipher, (&prefix).into());

    let mut plain_total = 0u64;
    let mut current = Zeroizing::new(vec![0u8; CHUNK_LEN]);
    let mut filled = read_full(input, &mut current)?;
    loop {
        plain_total += filled as u64;
        if filled < CHUNK_LEN {
            let mut last = encryptor
                .encrypt_last(aead_stream::aead::Payload {
                    msg: &current[..filled],
                    aad: &aad,
                })
                .map_err(|_| StorageError::Authentication)?;
            output.write_all(&last)?;
            zeroize::Zeroize::zeroize(&mut last);
            break;
        }
        // A full chunk is only "last" if the input ends exactly here; to keep
        // the format unambiguous a full chunk is never last, and an empty
        // final chunk follows instead.
        let chunk = encryptor
            .encrypt_next(aead_stream::aead::Payload {
                msg: &current[..],
                aad: &aad,
            })
            .map_err(|_| StorageError::Authentication)?;
        output.write_all(&chunk)?;
        filled = read_full(input, &mut current)?;
    }
    output.flush()?;
    Ok(plain_total)
}

/// Decrypt and authenticate a stream produced by [`encrypt`]. Nothing is
/// written for a chunk until that chunk has been authenticated; on any error
/// the caller must discard partial output.
pub fn decrypt(
    key: &SecretKey,
    context: &[u8],
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<u64> {
    let mut header = [0u8; HEADER_LEN];
    if read_full(input, &mut header)? != HEADER_LEN {
        return Err(StorageError::Framing);
    }
    if &header[..MAGIC.len()] != MAGIC || header[MAGIC.len()] != VERSION {
        return Err(StorageError::UnsupportedFormat);
    }
    let aad = associated_data(&header, context);
    let cipher = XChaCha20Poly1305::new(key.expose().into());
    let mut prefix = [0u8; NONCE_PREFIX_LEN];
    prefix.copy_from_slice(&header[MAGIC.len() + 1..]);
    let mut decryptor = DecryptorBE32::from_aead(cipher, (&prefix).into());

    let mut written = 0u64;
    let mut chunk = vec![0u8; CHUNK_LEN + TAG_LEN];
    loop {
        let filled = read_full(input, &mut chunk)?;
        if filled < TAG_LEN {
            // Ended before a last chunk: truncated.
            return Err(StorageError::Framing);
        }
        if filled < chunk.len() {
            let mut plain = decryptor
                .decrypt_last(aead_stream::aead::Payload {
                    msg: &chunk[..filled],
                    aad: &aad,
                })
                .map_err(|_| StorageError::Authentication)?;
            output.write_all(&plain)?;
            written += plain.len() as u64;
            zeroize::Zeroize::zeroize(&mut plain);
            let mut probe = [0u8; 1];
            if read_full(input, &mut probe)? != 0 {
                return Err(StorageError::Framing);
            }
            break;
        }
        let mut plain = decryptor
            .decrypt_next(aead_stream::aead::Payload {
                msg: &chunk[..],
                aad: &aad,
            })
            .map_err(|_| StorageError::Authentication)?;
        output.write_all(&plain)?;
        written += plain.len() as u64;
        zeroize::Zeroize::zeroize(&mut plain);
    }
    output.flush()?;
    Ok(written)
}

/// Push-style [`encrypt`] with the same format: bytes written are sealed
/// chunk by chunk. The stream is valid only after [`SealWriter::finish`].
pub struct SealWriter<W: Write> {
    output: W,
    encryptor: EncryptorBE32<XChaCha20Poly1305>,
    aad: Vec<u8>,
    pending: Zeroizing<Vec<u8>>,
}

impl<W: Write> SealWriter<W> {
    pub fn new(key: &SecretKey, context: &[u8], mut output: W) -> Result<Self> {
        let mut prefix = [0u8; NONCE_PREFIX_LEN];
        getrandom::fill(&mut prefix).map_err(|_| StorageError::Random)?;
        let mut header = [0u8; HEADER_LEN];
        header[..MAGIC.len()].copy_from_slice(MAGIC);
        header[MAGIC.len()] = VERSION;
        header[MAGIC.len() + 1..].copy_from_slice(&prefix);
        output.write_all(&header)?;
        let cipher = XChaCha20Poly1305::new(key.expose().into());
        Ok(Self {
            output,
            encryptor: EncryptorBE32::from_aead(cipher, (&prefix).into()),
            aad: associated_data(&header, context),
            pending: Zeroizing::new(Vec::with_capacity(CHUNK_LEN)),
        })
    }

    /// Seal the final chunk and return the underlying writer.
    pub fn finish(mut self) -> Result<W> {
        let last = self
            .encryptor
            .encrypt_last(aead_stream::aead::Payload {
                msg: &self.pending,
                aad: &self.aad,
            })
            .map_err(|_| StorageError::Authentication)?;
        self.output.write_all(&last)?;
        self.output.flush()?;
        Ok(self.output)
    }
}

impl<W: Write> Write for SealWriter<W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let taken = data.len().min(CHUNK_LEN - self.pending.len());
        self.pending.extend_from_slice(&data[..taken]);
        // As in `encrypt`, a full chunk is never the last one.
        if self.pending.len() == CHUNK_LEN {
            let chunk = self
                .encryptor
                .encrypt_next(aead_stream::aead::Payload {
                    msg: &self.pending,
                    aad: &self.aad,
                })
                .map_err(|_| std::io::Error::other("encryption failed"))?;
            self.output.write_all(&chunk)?;
            zeroize::Zeroize::zeroize(&mut *self.pending);
        }
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.output.flush()
    }
}

/// Pull-style [`decrypt`]: returns only authenticated plaintext.
pub struct OpenReader<R: Read> {
    input: R,
    /// `None` once the last chunk has been authenticated.
    decryptor: Option<DecryptorBE32<XChaCha20Poly1305>>,
    aad: Vec<u8>,
    plain: Zeroizing<Vec<u8>>,
    position: usize,
}

impl<R: Read> OpenReader<R> {
    pub fn new(key: &SecretKey, context: &[u8], mut input: R) -> Result<Self> {
        let mut header = [0u8; HEADER_LEN];
        if read_full(&mut input, &mut header)? != HEADER_LEN {
            return Err(StorageError::Framing);
        }
        if &header[..MAGIC.len()] != MAGIC || header[MAGIC.len()] != VERSION {
            return Err(StorageError::UnsupportedFormat);
        }
        let mut prefix = [0u8; NONCE_PREFIX_LEN];
        prefix.copy_from_slice(&header[MAGIC.len() + 1..]);
        let cipher = XChaCha20Poly1305::new(key.expose().into());
        Ok(Self {
            input,
            decryptor: Some(DecryptorBE32::from_aead(cipher, (&prefix).into())),
            aad: associated_data(&header, context),
            plain: Zeroizing::new(Vec::new()),
            position: 0,
        })
    }

    /// Authenticate the next chunk. Returns false at the end of the stream.
    fn fill(&mut self) -> Result<bool> {
        let Some(mut decryptor) = self.decryptor.take() else {
            return Ok(false);
        };
        let mut chunk = vec![0u8; CHUNK_LEN + TAG_LEN];
        let filled = read_full(&mut self.input, &mut chunk)?;
        if filled < TAG_LEN {
            return Err(StorageError::Framing);
        }
        let payload = aead_stream::aead::Payload {
            msg: &chunk[..filled],
            aad: &self.aad,
        };
        let plain = if filled < chunk.len() {
            decryptor.decrypt_last(payload)
        } else {
            let plain = decryptor.decrypt_next(payload);
            self.decryptor = Some(decryptor);
            plain
        };
        self.plain = Zeroizing::new(plain.map_err(|_| StorageError::Authentication)?);
        self.position = 0;
        Ok(true)
    }

    /// Fill `buffer` completely; a stream that ends first is an error.
    pub fn read_exact(&mut self, buffer: &mut [u8]) -> Result<()> {
        let mut done = 0;
        while done < buffer.len() {
            if self.position == self.plain.len() {
                if !self.fill()? {
                    return Err(StorageError::Framing);
                }
                continue;
            }
            let count = (buffer.len() - done).min(self.plain.len() - self.position);
            buffer[done..done + count]
                .copy_from_slice(&self.plain[self.position..self.position + count]);
            self.position += count;
            done += count;
        }
        Ok(())
    }

    /// Require that every byte has been consumed and the end authenticated.
    pub fn finish(mut self) -> Result<()> {
        while self.position == self.plain.len() {
            if !self.fill()? {
                return Ok(());
            }
        }
        Err(StorageError::Framing)
    }

    /// Authenticate everything that is left without keeping any of it.
    pub fn verify_rest(mut self) -> Result<()> {
        while self.fill()? {}
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTEXT: &[u8] = b"blob:synthetic-0001";

    fn sample(len: usize) -> Vec<u8> {
        (0..len).map(|index| (index % 251) as u8).collect()
    }

    fn seal(key: &SecretKey, plain: &[u8]) -> Vec<u8> {
        let mut sealed = Vec::new();
        encrypt(key, CONTEXT, &mut &plain[..], &mut sealed).unwrap();
        sealed
    }

    fn open(key: &SecretKey, context: &[u8], sealed: &[u8]) -> Result<Vec<u8>> {
        let mut plain = Vec::new();
        decrypt(key, context, &mut &sealed[..], &mut plain)?;
        Ok(plain)
    }

    #[test]
    fn round_trips_across_chunk_boundaries() {
        let key = SecretKey::generate().unwrap();
        for len in [
            0,
            1,
            CHUNK_LEN - 1,
            CHUNK_LEN,
            CHUNK_LEN + 1,
            3 * CHUNK_LEN,
            3 * CHUNK_LEN + 7,
        ] {
            let plain = sample(len);
            let sealed = seal(&key, &plain);
            let chunks = len / CHUNK_LEN + 1;
            assert_eq!(sealed.len(), HEADER_LEN + len + chunks * TAG_LEN, "{len}");
            assert_eq!(open(&key, CONTEXT, &sealed).unwrap(), plain, "{len}");
        }
    }

    #[test]
    fn push_and_pull_streams_match_the_one_shot_format() {
        let key = SecretKey::generate().unwrap();
        for len in [
            0,
            1,
            CHUNK_LEN - 1,
            CHUNK_LEN,
            CHUNK_LEN + 1,
            2 * CHUNK_LEN + 9,
        ] {
            let plain = sample(len);
            let mut writer = SealWriter::new(&key, CONTEXT, Vec::new()).unwrap();
            // Uneven writes must not change the chunking.
            for part in plain.chunks(10_007) {
                writer.write_all(part).unwrap();
            }
            let sealed = writer.finish().unwrap();
            assert_eq!(open(&key, CONTEXT, &sealed).unwrap(), plain, "{len}");

            let sealed = seal(&key, &plain);
            let mut reader = OpenReader::new(&key, CONTEXT, &sealed[..]).unwrap();
            let mut out = vec![0u8; len];
            for part in out.chunks_mut(9_973) {
                reader.read_exact(part).unwrap();
            }
            assert_eq!(out, plain, "{len}");
            reader.finish().unwrap();

            let reader = OpenReader::new(&key, CONTEXT, &sealed[..]).unwrap();
            reader.verify_rest().unwrap();
        }
    }

    #[test]
    fn the_pull_reader_rejects_tampering_truncation_and_unread_data() {
        let key = SecretKey::generate().unwrap();
        let plain = sample(2 * CHUNK_LEN + 100);
        let sealed = seal(&key, &plain);
        let verify =
            |bytes: &[u8]| OpenReader::new(&key, CONTEXT, bytes).and_then(OpenReader::verify_rest);
        assert!(verify(&sealed).is_ok());
        for len in [
            0,
            HEADER_LEN,
            HEADER_LEN + CHUNK_LEN + TAG_LEN,
            sealed.len() - 1,
        ] {
            assert!(verify(&sealed[..len]).is_err(), "truncated to {len}");
        }
        let mut flipped = sealed.clone();
        flipped[HEADER_LEN + CHUNK_LEN + 50] ^= 1;
        assert!(verify(&flipped).is_err());
        let mut extended = sealed.clone();
        extended.push(0);
        assert!(verify(&extended).is_err());

        let mut reader = OpenReader::new(&key, CONTEXT, &sealed[..]).unwrap();
        reader.read_exact(&mut [0u8; 10]).unwrap();
        assert!(matches!(reader.finish(), Err(StorageError::Framing)));
        let mut reader = OpenReader::new(&key, CONTEXT, &sealed[..]).unwrap();
        assert!(reader.read_exact(&mut vec![0u8; plain.len() + 1]).is_err());
    }

    #[test]
    fn ciphertext_hides_plaintext_and_is_randomized() {
        let key = SecretKey::generate().unwrap();
        let plain = b"ATRIVEO-SYNTHETIC-PLAINTEXT-MARKER-7f3c9a".repeat(100);
        let first = seal(&key, &plain);
        let second = seal(&key, &plain);
        assert_ne!(first, second, "fresh nonce prefix per blob");
        assert!(!first.windows(20).any(|window| plain.starts_with(window)));
    }

    #[test]
    fn every_kind_of_tampering_is_rejected() {
        let key = SecretKey::generate().unwrap();
        let plain = sample(2 * CHUNK_LEN + 100);
        let sealed = seal(&key, &plain);
        let full = CHUNK_LEN + TAG_LEN;

        // Bit flips in header, first chunk, last chunk and tag.
        for position in [
            3,
            9,
            HEADER_LEN + 10,
            HEADER_LEN + full + 5,
            sealed.len() - 1,
        ] {
            let mut bad = sealed.clone();
            bad[position] ^= 0x01;
            assert!(open(&key, CONTEXT, &bad).is_err(), "flip at {position}");
        }
        // Truncation: inside the header, at chunk boundaries, inside a chunk.
        for len in [
            0,
            HEADER_LEN - 1,
            HEADER_LEN,
            HEADER_LEN + full,
            HEADER_LEN + 2 * full,
            sealed.len() - 1,
        ] {
            assert!(
                open(&key, CONTEXT, &sealed[..len]).is_err(),
                "truncated to {len}"
            );
        }
        // Trailing data after the last chunk becomes part of it and fails
        // authentication.
        let mut extended = sealed.clone();
        extended.push(0);
        assert!(matches!(
            open(&key, CONTEXT, &extended),
            Err(StorageError::Authentication)
        ));
        // Swapped full chunks.
        let mut swapped = sealed.clone();
        let (a, b) = (
            HEADER_LEN..HEADER_LEN + full,
            HEADER_LEN + full..HEADER_LEN + 2 * full,
        );
        let first = sealed[a.clone()].to_vec();
        swapped[a].copy_from_slice(&sealed[b.clone()]);
        swapped[b].copy_from_slice(&first);
        assert!(open(&key, CONTEXT, &swapped).is_err());
        // Wrong key, wrong context (blob moved to another owner).
        assert!(open(&SecretKey::generate().unwrap(), CONTEXT, &sealed).is_err());
        assert!(open(&key, b"blob:synthetic-0002", &sealed).is_err());
        // Unknown version.
        let mut future = sealed.clone();
        future[MAGIC.len()] = 2;
        assert!(matches!(
            open(&key, CONTEXT, &future),
            Err(StorageError::UnsupportedFormat)
        ));
    }

    #[test]
    fn primitive_matches_published_xchacha20poly1305_vector() {
        // draft-irtf-cfrg-xchacha-03, appendix A.3.1.
        use aead_stream::aead::{Aead, Payload};
        use hex_literal::hex;
        let key = hex!("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
        let nonce = hex!("404142434445464748494a4b4c4d4e4f5051525354555657");
        let aad = hex!("50515253c0c1c2c3c4c5c6c7");
        let plaintext = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let expected = hex!(
            "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb"
            "731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b452"
            "2f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff9"
            "21f9664c97637da9768812f615c68b13b52e"
            "c0875924c1c7987947deafd8780acf49"
        );
        let sealed = XChaCha20Poly1305::new((&key).into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .unwrap();
        assert_eq!(sealed, expected);
    }

    #[test]
    fn known_answer_for_fixed_key_and_nonce() {
        // Pins the format: XChaCha20-Poly1305 with nonce = prefix || BE32
        // counter || last flag, AAD = header || len(context) || context.
        use aead_stream::aead::{Aead, Payload};
        let key = [0x42u8; 32];
        let prefix = [0x07u8; NONCE_PREFIX_LEN];
        let mut header = [0u8; HEADER_LEN];
        header[..8].copy_from_slice(MAGIC);
        header[8] = VERSION;
        header[9..].copy_from_slice(&prefix);
        let aad = associated_data(&header, CONTEXT);

        let mut nonce = [0u8; 24];
        nonce[..19].copy_from_slice(&prefix);
        nonce[23] = 1; // counter 0, last chunk
        let expected = XChaCha20Poly1305::new((&key).into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: b"synthetic",
                    aad: &aad,
                },
            )
            .unwrap();

        let mut sealed = header.to_vec();
        sealed.extend_from_slice(&expected);
        let plain = open(&SecretKey::from_bytes(key), CONTEXT, &sealed).unwrap();
        assert_eq!(plain, b"synthetic");
    }
}
