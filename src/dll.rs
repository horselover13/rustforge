// Raw game.dll handle, and the ability to call functions via a specific memory address.
// Unfortunately, we have to use the windows crate :(

use std::ffi::CString;
use std::mem;

use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::core::PCSTR;

/// Handle to store and call any DLL you want. Used for the game.dll wrapper.
#[derive(Clone, Copy)]
pub struct DllLoader {
    base: usize,
}

impl DllLoader {
    /// Resolve an already-loaded module by name, e.g. `Module::load("game.dll")`.
    /// Returns `None` if the DLL is not currently loaded.
    pub fn load(name: &str) -> Option<Self> {
        let c_name = CString::new(name).ok()?;
        let handle = unsafe { GetModuleHandleA(PCSTR(c_name.as_ptr() as *const u8)) }.ok()?;
        Some(Self {
            base: handle.0 as usize,
        })
    }

    /// Wrap a raw handle / base address obtained elsewhere
    /// (manual PEB walk, `LoadLibraryA`, a debugger, etc.).
    pub const fn from_raw(handle: usize) -> Self {
        Self { base: handle }
    }

    /// The DLL's in-memory base address.
    #[inline]
    pub const fn base(&self) -> usize {
        self.base
    }

    /// Absolute address of an RVA inside this module.
    #[inline]
    pub fn addr(&self, offset: usize) -> usize {
        self.base.wrapping_add(offset)
    }

    /// Return a typed function pointer for the function at `offset`.
    ///
    /// # Safety
    /// The caller must guarantee the following:
    /// - the function exists, at all
    /// - it has the exact function pattern it expects
    /// - they know what it returns (or doesn't) and they will handle it appropriately
    #[inline]
    pub unsafe fn fn_at<F>(&self, offset: usize) -> F {
        debug_assert!(self.base != 0, "Module base is null");
        let addr = self.addr(offset);
        debug_assert!(addr != 0, "Resolved address is null");
        // Go through `*const ()` so `transmute_copy` works regardless of F's
        // concrete function-pointer type (all are pointer-sized).
        let ptr: *const () = addr as *const ();
        unsafe { mem::transmute_copy(&ptr) }
    }
}
