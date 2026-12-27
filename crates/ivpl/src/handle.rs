use jni::sys::jlong;

use std::{
    any::{self, TypeId},
    collections::HashMap,
    ops::{Deref, DerefMut},
    panic,
    sync::{
        Arc, Condvar, LazyLock, Mutex, MutexGuard, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Handle(jlong);

#[derive(Debug)]
struct HandleMetadata {
    type_id: TypeId,
    type_name: &'static str,
    ptr: *mut (),
    /// Per-handle exclusion: `true` while a [`HandleRef`] guard exists for this
    /// entry. Waited on through `returned`; no map lock is held while waiting,
    /// so unrelated handles never block each other.
    borrowed: Mutex<bool>,
    returned: Condvar,
}

// SAFETY: `HandleMetadata` is only reached through `HANDLE_MEMORY` (lookups under
// the `RwLock`) or through an `Arc` clone owned by a `HandleRef` guard. The stored
// pointer is only dereferenced via `borrow`/`with`/`delete`, which check the
// `TypeId` first; a reference can only exist while the per-handle `borrowed` flag
// is held, and `delete` waits for that flag before freeing, so the pointer is only
// ever used as the type it was created with and never after its allocation is freed.
unsafe impl Send for HandleMetadata {}
// SAFETY: Same invariants as the `Send` impl above.
unsafe impl Sync for HandleMetadata {}

impl HandleMetadata {
    pub fn of<T: 'static>(ptr: *mut T) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: any::type_name::<T>(),
            ptr: ptr.cast(),
            borrowed: Mutex::new(false),
            returned: Condvar::new(),
        }
    }
}

static HANDLE_MEMORY: LazyLock<RwLock<HashMap<jlong, Arc<HandleMetadata>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Handle values are ids issued by this counter, not pointers: this fix
/// a previous problem where boxing a zero-sized type would yield a dangling
/// but aligned pointer that is shared by every allocation of that type,
/// so pointer values cannot be used as unique keys.
static NEXT_HANDLE_ID: AtomicU64 = AtomicU64::new(1);

/// Locks a per-handle flag, tolerating poisoning: a poisoned flag must not
/// panic inside `Drop`, which could abort the process.
fn lock_flag(flag: &Mutex<bool>) -> MutexGuard<'_, bool> {
    flag.lock().unwrap_or_else(|e| e.into_inner())
}

impl Handle {
    pub fn from<T: Sized + Send + Sync + 'static>(value: T) -> Self {
        let mut lock = HANDLE_MEMORY
            .write()
            .expect("Unable to acquire write lock for HANDLE_MEMORY");

        let ptr = Box::into_raw(Box::new(value));
        let handle = Self(NEXT_HANDLE_ID.fetch_add(1, Ordering::Relaxed) as jlong);
        lock.insert(handle.0, Arc::new(HandleMetadata::of::<T>(ptr)));

        handle
    }

    /// Borrows the value behind this handle, blocking while another guard for
    /// the same handle exists. The returned guard dereferences to `T` and
    /// releases the handle when dropped, so references cannot outlive it.
    ///
    /// # Panics
    /// Panics if the handle is unknown or holds a different type, like the
    /// removed `into` did.
    pub fn borrow<T: Sized + Send + Sync + 'static>(&self) -> HandleRef<T> {
        let cast_type_name = any::type_name::<T>();
        let entry = {
            let map = HANDLE_MEMORY
                .read()
                .expect("Unable to acquire read lock for HANDLE_MEMORY");
            match map.get(&self.0) {
                Some(entry) => Arc::clone(entry),
                None => panic!("Tried to cast an unknown handle in {}", cast_type_name),
            }
        };
        if entry.type_id != TypeId::of::<T>() {
            panic!(
                "Tried to cast an handle of type {} into {}",
                entry.type_name, cast_type_name
            );
        }
        // Take the per-handle flag. No map lock is held while waiting, so the
        // current guard holder can call back into unrelated handles.
        let mut borrowed = lock_flag(&entry.borrowed);
        while *borrowed {
            borrowed = entry
                .returned
                .wait(borrowed)
                .unwrap_or_else(|e| e.into_inner());
        }
        *borrowed = true;
        drop(borrowed);
        // `delete` may have removed the entry while we waited; re-validate
        // before handing out the pointer. While the flag is held, `delete`
        // cannot free the allocation.
        {
            let map = HANDLE_MEMORY
                .read()
                .expect("Unable to acquire read lock for HANDLE_MEMORY");
            let still_registered = matches!(map.get(&self.0), Some(e) if Arc::ptr_eq(e, &entry));
            if !still_registered {
                let mut borrowed = lock_flag(&entry.borrowed);
                *borrowed = false;
                entry.returned.notify_all();
                panic!("Tried to cast an unknown handle in {}", cast_type_name);
            }
        }
        let ptr = entry.ptr.cast::<T>();
        HandleRef { entry, ptr }
    }

    /// Runs `f` with exclusive access to the value behind this handle. The
    /// reference cannot escape the closure, so this is the preferred way to use
    /// a handle for short operations.
    pub fn with<T: Sized + Send + Sync + 'static, R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.borrow::<T>();
        f(&mut guard)
    }

    pub fn delete<T: Sized + Send + Sync + 'static>(self) {
        let cast_type_name = any::type_name::<T>();
        let entry = {
            let mut map = HANDLE_MEMORY
                .write()
                .expect("Unable to acquire write lock for HANDLE_MEMORY");
            match map.get(&self.0) {
                Some(entry) => {
                    if entry.type_id != TypeId::of::<T>() {
                        panic!(
                            "Tried to cast an handle of type {} into {}",
                            entry.type_name, cast_type_name
                        );
                    }
                    let entry = Arc::clone(entry);
                    map.remove(&self.0);
                    entry
                }
                None => panic!("Tried to cast an unknown handle in {}", cast_type_name),
            }
        };
        // Wait for any outstanding guard, then free outside every map lock.
        // New borrowers cannot find the entry anymore and panic as unknown.
        let mut borrowed = lock_flag(&entry.borrowed);
        while *borrowed {
            borrowed = entry
                .returned
                .wait(borrowed)
                .unwrap_or_else(|e| e.into_inner());
        }
        drop(borrowed);
        let ptr = entry.ptr;
        if panic::catch_unwind(|| {
            // SAFETY: `ptr` comes from `Box::into_raw` in `from` for this exact
            // `T` (enforced by the `TypeId` check above); the entry was removed
            // from the registry and no guard exists anymore (we waited for the
            // flag), so this is the unique owner of the allocation. The pointer
            // is captured as `*mut ()` so the closure stays `UnwindSafe` for
            // any `T`.
            unsafe { drop(Box::from_raw(ptr.cast::<T>())) }
        })
        .is_err()
        {
            println!("Unable to deallocate an handle of type {}", cast_type_name);
        }
    }

    /// Get the raw handle value for use in native methods
    pub fn raw(&self) -> jlong {
        self.0
    }

    pub fn from_raw(value: jlong) -> Self {
        match HANDLE_MEMORY
            .read()
            .expect("Unable to acquire read lock for HANDLE_MEMORY")
            .get(&value)
        {
            Some(_) => Self(value),
            None => panic!("Tried to create Handle from an unknown id"),
        }
    }
}

/// Guard returned by [`Handle::borrow`]. Dereferences to the handled value and
/// releases the per-handle exclusion when dropped. Contains a raw pointer, so
/// it is `!Send + !Sync` and cannot cross threads. Forgetting it (e.g. with
/// `mem::forget`) leaves the handle borrowed forever.
pub struct HandleRef<T> {
    entry: Arc<HandleMetadata>,
    ptr: *mut T,
}

impl<T> Deref for HandleRef<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: `ptr` comes from `Box::into_raw` in `from` for this exact `T`
        // (checked in `borrow`); the per-handle flag is held from `borrow` until
        // `Drop`, and `delete` waits for that flag before freeing, so the
        // allocation outlives every reference derived from this guard. The `Arc`
        // keeps the entry itself alive.
        unsafe { &*self.ptr }
    }
}

impl<T> DerefMut for HandleRef<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: same as `Deref`, plus `&mut self` ensures a single reference
        // is derived from this guard at a time, and the per-handle flag excludes
        // guards created from other `Handle` values for the same entry.
        unsafe { &mut *self.ptr }
    }
}

impl<T> Drop for HandleRef<T> {
    fn drop(&mut self) {
        let mut borrowed = lock_flag(&self.entry.borrowed);
        *borrowed = false;
        self.entry.returned.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use serial_test::serial;

    use super::*;

    struct TestStruct;
    struct OtherTestStruct;

    #[test]
    #[serial]
    fn should_work_on_valid() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from(TestStruct);
        handle.with::<TestStruct, _>(|_| ());
    }

    #[test]
    #[serial]
    fn should_reborrow_after_guard_drop() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from(TestStruct);
        {
            let _guard = handle.borrow::<TestStruct>();
        }
        drop(handle.borrow::<TestStruct>());
    }

    #[test]
    #[serial]
    fn should_not_collide_on_zst_handles() {
        HANDLE_MEMORY.clear_poison();
        let handle_a = Handle::from(TestStruct);
        let handle_b = Handle::from(OtherTestStruct);
        assert_ne!(handle_a.raw(), handle_b.raw());
        drop(handle_a.borrow::<TestStruct>());
        drop(handle_b.borrow::<OtherTestStruct>());
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_on_unknown_handle() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from_raw(0);
        drop(handle.borrow::<TestStruct>());
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_on_miss_typed_handle() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from(TestStruct);
        drop(handle.borrow::<OtherTestStruct>());
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_deleting_unknown_handle() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from_raw(0);
        handle.delete::<TestStruct>();
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_deleting_miss_typed_handle() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from(TestStruct);
        handle.delete::<OtherTestStruct>();
    }
}
