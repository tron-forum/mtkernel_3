//! The portable kernel. It is ported from `kernel/` module by module.

#![no_std]

#[cfg(use_alarmhandler)]
pub mod alarm;
pub mod check;
pub mod cpu;
pub mod cpuctl;
#[cfg(use_cyclichandler)]
pub mod cyclic;
#[cfg(use_device)]
pub mod device;
#[cfg(use_device)]
pub mod deviceio;
#[cfg(use_eventflag)]
pub mod eventflag;
#[cfg(any(use_cyclichandler, use_alarmhandler))]
mod handler;
pub mod init;
pub mod inittask;
pub mod int;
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
pub mod misc_calls;
#[cfg(use_mutex)]
pub mod mutex;
pub mod object;
#[cfg(use_dbgspt)]
pub mod objname;
pub mod power;
pub mod queue;
pub mod ready_queue;
#[cfg(all(use_legacy_api, use_rendezvous))]
pub mod rendezvous;
#[cfg(use_semaphore)]
pub mod semaphore;
pub mod sysinit;
#[cfg(use_timemanagement)]
pub mod system_time;
pub mod task;
pub mod task_manage;
pub mod task_sync;
pub mod timer;
pub mod tstdlib;
pub mod wait;
