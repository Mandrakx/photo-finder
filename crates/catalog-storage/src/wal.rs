//! One WAL-index for all SQLite connections to a core. The provider excludes
//! other processes; SQLite can rebuild every region from the durable WAL.
use rusqlite::ffi::*;
use std::cell::UnsafeCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::ptr;

#[repr(align(8))]
struct Region(UnsafeCell<[u8; 32768]>);

#[derive(Default)]
pub(crate) struct Index {
    // Boxes keep addresses stable as more regions are mapped. SQLite coordinates
    // individual field reads/writes through shm locks, atomics and xShmBarrier.
    pages: HashMap<i32, Box<Region>>,
    mapped: HashSet<u64>,
    holders: [HashMap<u64, bool>; 8],
    pending_delete: bool,
}

impl Index {
    pub fn map(&mut self, owner: u64, page: i32, extend: bool) -> *mut c_void {
        self.mapped.insert(owner);
        if extend {
            self.pages
                .entry(page)
                .or_insert_with(|| Box::new(Region(UnsafeCell::new([0; 32768]))));
        }
        self.pages
            .get(&page)
            .map_or(ptr::null_mut(), |region| region.0.get().cast())
    }

    pub fn change_lock(&mut self, owner: u64, start: i32, count: i32, flags: i32) -> i32 {
        if start < 0 || count < 1 || start.checked_add(count).is_none_or(|n| n > 8) {
            return SQLITE_IOERR_SHMLOCK;
        }
        let slots = &mut self.holders[start as usize..(start + count) as usize];
        let exclusive = flags & SQLITE_SHM_EXCLUSIVE != 0;
        if flags & SQLITE_SHM_UNLOCK != 0 {
            for slot in slots {
                slot.remove(&owner);
            }
        } else {
            if slots.iter().any(|slot| {
                slot.iter()
                    .any(|(id, writer)| *id != owner && (*writer || exclusive))
            }) {
                return SQLITE_BUSY;
            }
            for slot in slots {
                slot.insert(owner, exclusive);
            }
        }
        SQLITE_OK
    }

    pub fn unmap(&mut self, owner: u64, delete: bool) {
        for slot in &mut self.holders {
            slot.remove(&owner);
        }
        self.mapped.remove(&owner);
        self.pending_delete |= delete;
        if self.pending_delete && self.mapped.is_empty() {
            self.pages.clear();
            self.pending_delete = false;
        }
    }
}
