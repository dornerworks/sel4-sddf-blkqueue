/*
 * Copyright 2026, DornerWorks
 *
 * SPDX-License-Identifier: BSD-2-Clause
 */

use core::ptr::NonNull;

use sel4_shared_memory::{SharedMemoryRef, map_field};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

pub const BLK_STORAGE_INFO_REGION_SIZE: usize = 0x1000;
pub const BLK_MAX_SERIAL_NUMBER: usize = 63;

#[repr(C)]
#[derive(Debug, Copy, Clone, FromBytes, IntoBytes, Immutable, KnownLayout)]
pub struct RawBlkStorageInfo {
    pub serial_number: [u8; BLK_MAX_SERIAL_NUMBER + 1],
    pub read_only: u8,
    pub ready: u8,
    pub sector_size: u16,
    pub block_size: u16,
    pub queue_depth: u16,
    pub cylinders: u16,
    pub heads: u16,
    pub blocks: u16,
    _padding: [u8; 2],
    pub capacity: u64,
}

pub struct StorageInfo<'a> {
    inner: SharedMemoryRef<'a, RawBlkStorageInfo>,
}

impl<'a> StorageInfo<'a> {
    pub fn new (inner: SharedMemoryRef<'a, RawBlkStorageInfo>) -> Self {
        Self {
            inner
        }
    }

    pub unsafe fn from_vaddr(vaddr: *mut u8) -> Self {
        let ptr = NonNull::new(vaddr as *mut RawBlkStorageInfo);
        let storage_info = unsafe {
            SharedMemoryRef::new(
                ptr.unwrap_or_else(|| panic!("!{} is null", stringify!(ptr))),
            )
        };
        
        Self::new(
            storage_info,
        )
    }

    pub fn is_ready(&self) -> bool {
        let ptr = self.inner.as_ptr();
        let ready = map_field!(ptr.ready).read() != 0;
        ready
    }

    pub fn set_ready(&mut self, ready: bool) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.ready).write(ready as u8);
    }

    pub fn set_serial_number(&mut self, serial: &[u8]) {
        let mut buf = [0u8; BLK_MAX_SERIAL_NUMBER + 1];
        let len = serial.len().min(BLK_MAX_SERIAL_NUMBER);
        buf[..len].copy_from_slice(&serial[..len]);
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.serial_number).write(buf);
    }

    pub fn set_read_only(&mut self, read_only: bool) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.read_only).write(read_only as u8);
    }

    pub fn set_sector_size(&mut self, sector_size: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.sector_size).write(sector_size as u16);
    }

    pub fn set_block_size(&mut self, block_size: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.block_size).write(block_size as u16);
    }

    pub fn set_queue_depth(&mut self, queue_depth: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.queue_depth).write(queue_depth as u16);
    }

    pub fn set_cylinders(&mut self, cylinders: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.cylinders).write(cylinders as u16);
    }

    pub fn set_heads(&mut self, heads: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.heads).write(heads as u16);
    }

    pub fn set_blocks(&mut self, blocks: u16) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.blocks).write(blocks as u16);
    }

    pub fn set_capacity(&mut self, capacity: u64) {
        let ptr = self.inner.as_mut_ptr();
        map_field!(ptr.capacity).write(capacity as u64);
    }
}
