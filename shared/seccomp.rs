//! Android kills an app that makes a system call its filter does not list, and which calls it lists depends on the
//! Android version: `statx`, which rustix makes on 32-bit devices, is only there from Android 11 on. Libraries know
//! what to do when the kernel is too old for a call, so a forbidden call answers just that. Included with `#[path]`.

/// Makes forbidden system calls fail with `ENOSYS` in place of ending the process. Call it first thing.
pub fn install() {
    // SAFETY: a zeroed `sigaction` is a valid one, and the handler touches nothing but its own arguments.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = forbidden as *const () as usize;
        action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
        libc::sigaction(libc::SIGSYS, &action, std::ptr::null_mut());
    }
}

/// The filter has skipped the call and left its registers as they were: only the result is missing.
extern "C" fn forbidden(signal: libc::c_int, info: *mut libc::siginfo_t, context: *mut libc::c_void) {
    /// `si_code` of a call stopped by the filter.
    const SYS_SECCOMP: libc::c_int = 1;
    // SAFETY: the kernel passes a valid `siginfo_t` and the interrupted thread's `ucontext_t`.
    unsafe {
        if (*info).si_code != SYS_SECCOMP {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
            return;
        }
        let machine = &mut (*context.cast::<libc::ucontext_t>()).uc_mcontext;
        #[cfg(target_arch = "aarch64")]
        {
            machine.regs[0] = -i64::from(libc::ENOSYS) as _;
        }
        #[cfg(target_arch = "arm")]
        {
            machine.arm_r0 = -libc::ENOSYS as _;
        }
        #[cfg(target_arch = "x86")]
        {
            machine.gregs[libc::REG_EAX as usize] = -libc::ENOSYS as _;
        }
        #[cfg(target_arch = "x86_64")]
        {
            machine.gregs[libc::REG_RAX as usize] = -i64::from(libc::ENOSYS) as _;
        }
    }
}
