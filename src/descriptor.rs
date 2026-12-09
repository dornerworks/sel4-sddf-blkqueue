/*
 * Copyright 2026, DornerWorks
 *
 * SPDX-License-Identifier: BSD-2-Clause
 */

use zerocopy::{FromBytes, IntoBytes};

#[repr(u32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BlkReqCode {
    Read = 0,
    Write = 1,
    Flush = 2,
    Barrier = 3,
}

impl TryFrom<u32> for BlkReqCode {
    type Error = u32;

    fn try_from (value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Read),
            1 => Ok(Self::Write),
            2 => Ok(Self::Flush),
            3 => Ok(Self::Barrier),
            other => Err(other),
        }
    }
}

#[repr(u32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BlkRespStatus {
    Ok = 0,
    ErrUnspec = 1,
    ErrInvalidParam = 2,
    ErrIo = 3,
    ErrNoDevice = 4,
}

impl TryFrom<u32> for BlkRespStatus {
    type Error = u32;

    fn try_from (value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Ok),
            1 => Ok(Self::ErrUnspec),
            2 => Ok(Self::ErrInvalidParam),
            3 => Ok(Self::ErrIo),
            4 => Ok(Self::ErrNoDevice),
            other => Err(other),
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, IntoBytes, FromBytes)]
pub struct BlkReq {
    code: u32,
    _padding0: [u8; 4],
    io_or_offset: u64,
    block_number: u64,
    count: u16,
    _padding1: [u8; 2],
    id: u32,
}

impl BlkReq {
    pub fn new(code: BlkReqCode, io_or_offset: u64, block_number: u64, count: u16, id: u32) -> Self {
        Self { 
            code: code as u32,
            _padding0: [0; 4],
            io_or_offset,
            block_number,
            count,
            _padding1: [0; 2],
            id,
        }
    }

    pub fn code(&self) -> Result<BlkReqCode, u32> {
        BlkReqCode::try_from(self.code)
    }

    pub fn io_or_offset(&self) -> u64 {
        self.io_or_offset
    }

    pub fn block_number(&self) -> u64 {
        self.block_number
    }

    pub fn count(&self) -> u16 {
        self.count
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn set_code(&mut self, code: BlkReqCode) {
        self.code = code as u32;
    }

    pub fn set_io_or_offset(&mut self, io_or_offset: u64) {
        self.io_or_offset = io_or_offset
    }

    pub fn set_block_number(&mut self, block_number: u64) {
        self.block_number = block_number
    }

    pub fn set_count(&mut self, count: u16) {
        self.count = count
    }

    pub fn set_id(&mut self, id: u32) {
        self.id = id
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, IntoBytes, FromBytes)]
pub struct BlkResp {
    status: u32,
    success_count: u16,
    _padding: [u8; 2],
    id: u32,
}

impl BlkResp {
    pub fn new(status: BlkRespStatus, success_count: u16, id: u32) -> Self {
        Self { 
            status: status as u32,
            success_count,
            _padding: [0, 2],
            id,
        }
    }

    pub fn status(&self) -> Result<BlkRespStatus, u32> {
        BlkRespStatus::try_from(self.status)
    }

    pub fn success_count(&self) -> u16 {
        self.success_count
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn set_status(&mut self, status: BlkRespStatus) {
        self.status = status as u32;
    }

    pub fn set_success_count(&mut self, success_count: u16) {
        self.success_count = success_count
    }

    pub fn set_id(&mut self, id: u32) {
        self.id = id
    }
}
