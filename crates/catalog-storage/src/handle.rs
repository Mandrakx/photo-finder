use super::{lock, Core, Kind, LogicalFile};
use std::io::{self, ErrorKind, SeekFrom};
use std::sync::{Arc, MutexGuard};

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LockKind {
    #[default]
    None,
    Shared,
    Reserved,
    Pending,
    Exclusive,
}

pub(crate) struct Handle {
    pub core: Arc<Core>,
    pub kind: Kind,
    pub id: u64,
    pub readonly: bool,
}

impl Handle {
    fn file(&self) -> MutexGuard<'_, Box<dyn LogicalFile>> {
        lock(&self.core.files[self.kind as usize])
    }

    fn writable(&self) -> io::Result<()> {
        if self.readonly {
            Err(ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        lock(&self.core.locks).remove(&self.id);
        lock(&self.core.index).unmap(self.id, false);
    }
}

impl Handle {
    pub(super) fn size(&self) -> io::Result<u64> {
        self.file().seek(SeekFrom::End(0))
    }

    pub(super) fn read_exact_at(&mut self, mut bytes: &mut [u8], offset: u64) -> io::Result<()> {
        let mut file = self.file();
        file.seek(SeekFrom::Start(offset))?;
        while !bytes.is_empty() {
            match file.read(bytes) {
                Ok(0) => {
                    bytes.fill(0); // SQLite requires a zero-filled remainder on a short read.
                    return Err(ErrorKind::UnexpectedEof.into());
                }
                Ok(n) => bytes = &mut bytes[n..],
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub(super) fn write_all_at(&mut self, bytes: &[u8], offset: u64) -> io::Result<()> {
        self.writable()?;
        let mut file = self.file();
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(bytes)
    }

    pub(super) fn sync(&mut self, _: bool) -> io::Result<()> {
        self.file().sync_all()
    }

    pub(super) fn set_len(&mut self, len: u64) -> io::Result<()> {
        self.writable()?;
        self.file().set_len(len)
    }

    pub(super) fn lock(&mut self, requested: LockKind) -> io::Result<bool> {
        use LockKind::*;
        let mut locks = lock(&self.core.locks);
        let current = locks.get(&self.id).copied().unwrap_or(None);
        let strongest_other = locks
            .iter()
            .filter(|(k, _)| **k != self.id)
            .map(|(_, v)| *v)
            .fold(None, |a, b| if a > b { a } else { b });
        let allowed = requested <= current
            || match requested {
                None => true,
                Shared => strongest_other < Pending,
                Reserved | Pending => strongest_other <= Shared,
                Exclusive => strongest_other == None,
            };
        if allowed {
            if requested == None {
                locks.remove(&self.id);
            } else {
                locks.insert(self.id, requested);
            }
        } else if requested == Exclusive && current >= Shared && strongest_other == Shared {
            locks.insert(self.id, Pending);
        }
        Ok(allowed)
    }
    pub(super) fn reserved(&mut self) -> io::Result<bool> {
        Ok(lock(&self.core.locks)
            .values()
            .any(|mode| *mode >= LockKind::Reserved))
    }
}
