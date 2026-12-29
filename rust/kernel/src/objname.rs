//! Object names for the debugger (was `kernel/tkernel/objname.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, ID, UINT};

/// Where the object keeps its name.
#[cfg(use_object_name)]
unsafe fn name_of(objtype: UINT, id: ID) -> Result<*mut u8, ER> {
    // Some kinds may be configured out
    #[allow(unused_imports)]
    use trs_types::{
        TN_ALM, TN_CYC, TN_FLG, TN_MBF, TN_MBX, TN_MPF, TN_MPL, TN_MTX, TN_POR, TN_SEM, TN_TSK,
    };

    extern "C" {
        fn knl_task_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_semaphore)]
        fn knl_semaphore_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_eventflag)]
        fn knl_eventflag_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_mailbox)]
        fn knl_mailbox_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_messagebuffer)]
        fn knl_messagebuffer_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(all(use_legacy_api, use_rendezvous))]
        fn knl_rendezvous_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_mutex)]
        fn knl_mutex_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_memorypool)]
        fn knl_memorypool_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_fix_memorypool)]
        fn knl_fix_memorypool_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_cyclichandler)]
        fn knl_cyclichandler_getname(id: ID, name: *mut *mut u8) -> ER;
        #[cfg(use_alarmhandler)]
        fn knl_alarmhandler_getname(id: ID, name: *mut *mut u8) -> ER;
    }

    let mut name: *mut u8 = core::ptr::null_mut();
    let ercd = match objtype as trs_types::INT {
        TN_TSK => knl_task_getname(id, &mut name),
        #[cfg(use_semaphore)]
        TN_SEM => knl_semaphore_getname(id, &mut name),
        #[cfg(use_eventflag)]
        TN_FLG => knl_eventflag_getname(id, &mut name),
        #[cfg(use_mailbox)]
        TN_MBX => knl_mailbox_getname(id, &mut name),
        #[cfg(use_messagebuffer)]
        TN_MBF => knl_messagebuffer_getname(id, &mut name),
        #[cfg(all(use_legacy_api, use_rendezvous))]
        TN_POR => knl_rendezvous_getname(id, &mut name),
        #[cfg(use_mutex)]
        TN_MTX => knl_mutex_getname(id, &mut name),
        #[cfg(use_memorypool)]
        TN_MPL => knl_memorypool_getname(id, &mut name),
        #[cfg(use_fix_memorypool)]
        TN_MPF => knl_fix_memorypool_getname(id, &mut name),
        #[cfg(use_cyclichandler)]
        TN_CYC => knl_cyclichandler_getname(id, &mut name),
        #[cfg(use_alarmhandler)]
        TN_ALM => knl_alarmhandler_getname(id, &mut name),
        _ => trs_types::E_PAR,
    };
    if ercd == trs_types::E_OK {
        Ok(name)
    } else {
        Err(ercd)
    }
}

/// Copy a name, from or to an object.
#[cfg(use_object_name)]
unsafe fn copy_name(to: *mut u8, from: *const u8) {
    crate::tstdlib::knl_strncpy(to.cast(), from.cast(), trs_types::OBJECT_NAME_LENGTH);
}

#[no_mangle]
pub unsafe extern "C" fn td_ref_dsname(_type: UINT, _id: ID, _dsname: *mut u8) -> ER {
    #[cfg(use_object_name)]
    let result = name_of(_type, _id).map(|name| {
        copy_name(_dsname, name);
        trs_types::E_OK
    });
    #[cfg(not(use_object_name))]
    let result = Err(trs_types::E_NOSPT);
    crate::check::code(result)
}

#[no_mangle]
pub unsafe extern "C" fn td_set_dsname(_type: UINT, _id: ID, _dsname: *const u8) -> ER {
    #[cfg(use_object_name)]
    let result = name_of(_type, _id).map(|name| {
        copy_name(name, _dsname);
        trs_types::E_OK
    });
    #[cfg(not(use_object_name))]
    let result = Err(trs_types::E_NOSPT);
    crate::check::code(result)
}
