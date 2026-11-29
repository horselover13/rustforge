// Wrapper for game.dll, uses the dll module

use std::sync::OnceLock;

use crate::dll::DllLoader;

#[derive(Clone, Copy)]
pub struct GameDll {
    dll_handle: DllLoader,
}

impl GameDll {
    /// Gets the GameDll handle, since its a singleton. This one is a bit different than
    /// HellForgeApi, because it isn't guaranteed to be used. This is only for when you gotta call
    /// a raw game function.
    ///
    /// Panics only, and only if, game.dll somehow doesn't exist. Otherwise, it initializes the
    /// game.dll handle if it doesn't exist, or it returns one.
    pub fn get() -> Self {
        static CACHE: OnceLock<GameDll> = OnceLock::new();
        *CACHE.get_or_init(|| Self::try_get().expect("game.dll is not loaded in this process"))
    }

    /// Non-panicking variant, for startup probes or tests.
    pub fn try_get() -> Option<Self> {
        DllLoader::load("game.dll").map(|dll_handle| Self { dll_handle })
    }

    /// Access the underlying generic `dll_handle` (useful for generic helpers).
    #[inline]
    pub const fn dll_handle(&self) -> &DllLoader {
        &self.dll_handle
    }

    #[inline]
    pub const fn base(&self) -> usize {
        self.dll_handle.base()
    }

    /// Absolute address of an RVA inside `game.dll`.
    #[inline]
    pub fn addr(&self, offset: usize) -> usize {
        self.dll_handle.addr(offset)
    }

    /// Typed function pointer for the function at `offset`.
    ///
    /// # Safety
    /// Exact same as [DllLoader::fn_at]
    #[inline]
    pub unsafe fn fn_at<F>(&self, offset: usize) -> F { unsafe {
        self.dll_handle.fn_at(offset)
    }}
}
