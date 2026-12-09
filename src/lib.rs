/*
 * Copyright 2026, DornerWorks
 *
 * SPDX-License-Identifier: BSD-2-Clause
 */

#![no_std]

mod descriptor;
mod storage_info;

use core::ptr::NonNull;

use sel4_shared_memory::{SharedMemoryPtr, SharedMemoryRef, map_field};

pub use descriptor::{BlkReq, BlkReqCode, BlkResp, BlkRespStatus};
pub use storage_info::{BLK_MAX_SERIAL_NUMBER, BLK_STORAGE_INFO_REGION_SIZE, RawBlkStorageInfo, StorageInfo};

pub const BLK_TRANSFER_SIZE: usize = 4096;

#[repr(C)]
#[derive(Debug)]
pub struct RawBlkReqQueue {
    pub head: u32,
    pub tail: u32,
    pub plugged: u8,
    pub buffers: [BlkReq; 0],
}

#[repr(C)]
#[derive(Debug)]
pub struct RawBlkRespQueue {
    pub head: u32,
    pub tail: u32,
    pub buffers: [BlkResp; 0],
}

pub struct BlkQueueHandle<'a> {
    req: SharedMemoryRef<'a, RawBlkReqQueue>,
    resp: SharedMemoryRef<'a, RawBlkRespQueue>,
    capacity: u32,
}

impl<'a> BlkQueueHandle<'a> {
    pub fn new(req: SharedMemoryRef<'a, RawBlkReqQueue>, resp: SharedMemoryRef<'a, RawBlkRespQueue>, capacity: u32) -> Self {
        Self {
            req,
            resp,
            capacity,
        }
    }

    pub fn from_vaddrs(req_vaddr: *mut u8, resp_vaddr: *mut u8, capacity: u32) -> Self {
        let req_ptr = NonNull::new(req_vaddr as *mut RawBlkReqQueue);
        let resp_ptr = NonNull::new(resp_vaddr as *mut RawBlkRespQueue);
        
        let req = unsafe {
            SharedMemoryRef::new(
                req_ptr.unwrap_or_else(|| panic!("!{} is null", stringify!(req_ptr))),
            )
        };
        let resp = unsafe {
            SharedMemoryRef::new(
                resp_ptr.unwrap_or_else(|| panic!("!{} is null", stringify!(resp_ptr))),
            )
        };
        
        Self::new(
            req, 
            resp, 
            capacity,
        )
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    pub fn req_head(&self) -> u32 {
        let ptr = self.req.as_ptr();
        map_field!(ptr.head).read()
    }

    pub fn req_tail(&self) -> u32 {
        let ptr = self.req.as_ptr();
        map_field!(ptr.tail).read()
    }

    pub fn resp_head(&self) -> u32 {
        let ptr = self.resp.as_ptr();
        map_field!(ptr.head).read()
    }

    pub fn resp_tail(&self) -> u32 {
        let ptr = self.resp.as_ptr();
        map_field!(ptr.tail).read()
    }

    pub fn req_length(&self) -> u32 {
        // TODO: Should we use wrapping subtraction here?
        let ptr = self.req.as_ptr();
        map_field!(ptr.tail).read() - map_field!(ptr.head).read()
    }

    pub fn resp_length(&self) -> u32 {
        // TODO: Should we use wrapping subtraction here?
        let ptr = self.resp.as_ptr();
        map_field!(ptr.tail).read() - map_field!(ptr.head).read()
    }

    pub fn req_is_empty(&self) -> bool {
        self.req_length() == 0
    }

    pub fn resp_is_empty(&self) -> bool {
        self.resp_length() == 0
    }

    pub fn req_is_full(&self) -> bool {
        self.req_length() == self.capacity
    }

    pub fn resp_is_full(&self) -> bool {
        self.resp_length() == self.capacity
    }

    pub fn enqueue_req(&mut self, req: BlkReq) -> Result<(), ()> {
        if self.req_is_full() {
            return Err(());
        }

        let tail = self.req_tail();
        let capacity = self.capacity;
        let ptr = self.req.as_mut_ptr();
        Self::get_buffer(map_field!(ptr.buffers), tail, capacity).write(req);

        Self::thread_memory_release();
        map_field!(ptr.tail).write(tail + 1); // TODO: Wrapping add?
        Ok(())
    }

    pub fn enqueue_resp(&mut self, resp: BlkResp) -> Result<(), ()> {
        if self.resp_is_full() {
            return Err(());
        }

        let tail = self.resp_tail();
        let capacity = self.capacity;
        let ptr = self.resp.as_mut_ptr();
        Self::get_buffer(map_field!(ptr.buffers), tail, capacity).write(resp);

        Self::thread_memory_release();
        map_field!(ptr.tail).write(tail + 1); // TODO: Wrapping add?
        Ok(())
    }

    pub fn dequeue_req(&mut self) -> Option<BlkReq> {
        if self.req_is_empty() {
            None
        } else {
            let head = self.req_head();
            let capacity = self.capacity;
            let ptr = self.req.as_mut_ptr();
            let buffer = Self::get_buffer(map_field!(ptr.buffers), head, capacity).read();

            Self::thread_memory_release();
            map_field!(ptr.head).write(head + 1);
            Some(buffer)
        }
    }

    pub fn dequeue_resp(&mut self) -> Option<BlkResp> {
        if self.resp_is_empty() {
            None
        } else {
            let head = self.resp_head();
            let capacity = self.capacity;
            let ptr = self.resp.as_mut_ptr();
            let buffer = Self::get_buffer(map_field!(ptr.buffers), head, capacity).read();

            Self::thread_memory_release();
            map_field!(ptr.head).write(head + 1);
            Some(buffer)
        }
    }

    pub fn plug_req(&mut self) {
        let ptr = self.req.as_mut_ptr();
        map_field!(ptr.plugged).write(1);
    }

    pub fn unplug_req(&mut self) {
        let ptr = self.req.as_mut_ptr();
        map_field!(ptr.plugged).write(0);
    }

    pub fn req_is_plugged(&self) -> bool {
        let ptr = self.req.as_ptr();
        map_field!(ptr.plugged).read() != 0
    }

    fn get_buffer<T>(arr: SharedMemoryPtr<'_, [T; 0]>, index: u32, capacity: u32) -> SharedMemoryPtr<'_, T> {
        let index = {index % capacity} as usize;
        unsafe {
            arr.map(|p| p.cast::<T>().add(index))
        }
    }

    fn thread_memory_release() {
        core::sync::atomic::fence(core::sync::atomic::Ordering::Release);
    }
}
