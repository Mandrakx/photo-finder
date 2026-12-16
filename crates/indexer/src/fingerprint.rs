use std::io::{self, Read};
use std::time::SystemTime;

use source_access::{open_original, SourceRef};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ExactFingerprint {
    pub byte_size: u64,
    pub blake3: [u8; 32],
}

/// Identifie le contenu complet de la révision observée lors de l’inventaire.
/// Une lecture partielle ou un écart de révision ne fournit aucune empreinte.
pub fn fingerprint_original(
    source: &SourceRef,
    byte_size: u64,
    modified: SystemTime,
) -> io::Result<ExactFingerprint> {
    let (mut original, before) = open_original(source)?;
    if before.len() != byte_size || before.modified()? != modified {
        return Err(changed_revision());
    }
    let fingerprint = hash_stream(&mut original, byte_size)?;
    let after = original.metadata()?;
    if after.len() != byte_size || after.modified()? != modified {
        return Err(changed_revision());
    }
    Ok(fingerprint)
}

fn hash_stream(input: impl Read, byte_size: u64) -> io::Result<ExactFingerprint> {
    let mut hasher = blake3::Hasher::new();
    let read = io::copy(&mut input.take(byte_size.saturating_add(1)), &mut hasher)?;
    if read != byte_size {
        return Err(changed_revision());
    }
    Ok(ExactFingerprint {
        byte_size,
        blake3: *hasher.finalize().as_bytes(),
    })
}

fn changed_revision() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "La révision du fichier a changé.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_incomplete_and_failed_reads() {
        struct FailedRead;
        impl Read for FailedRead {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("lecture arrêtée"))
            }
        }

        assert!(hash_stream(&b"abc"[..], 4).is_err());
        assert!(hash_stream(&b"abc"[..], 2).is_err());
        let failed_read = b"abc".as_slice().chain(FailedRead);
        assert_eq!(
            hash_stream(failed_read, 3).unwrap_err().kind(),
            io::ErrorKind::Other
        );
    }
}
