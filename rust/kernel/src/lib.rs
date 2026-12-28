//! The portable kernel. It is ported from `kernel/` module by module.

#![no_std]

pub mod check;
pub mod cpu;
#[cfg(use_eventflag)]
pub mod eventflag;
pub mod klock;
#[cfg(use_mailbox)]
pub mod mailbox;
#[cfg(any(use_imalloc, use_memorypool))]
pub mod memory;
#[cfg(use_fix_memorypool)]
pub mod mempfix;
#[cfg(use_memorypool)]
pub mod mempool;
#[cfg(use_messagebuffer)]
pub mod messagebuf;
#[cfg(use_mutex)]
pub mod mutex;
pub mod object;
pub mod queue;
pub mod ready_queue;
#[cfg(all(use_legacy_api, use_rendezvous))]
pub mod rendezvous;
#[cfg(use_semaphore)]
pub mod semaphore;
pub mod task;
pub mod timer;
pub mod tstdlib;
pub mod wait;
