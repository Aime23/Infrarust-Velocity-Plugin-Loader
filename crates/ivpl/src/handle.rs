use jni::sys::jlong;

use std::{
    any::{self, TypeId},
    collections::HashMap,
    panic,
    sync::{
        LazyLock, RwLock,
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
}

// SAFETY: `HandleMetadata` is only accessed through `HANDLE_MEMORY`, whose
// `RwLock` guards every access. The stored pointer is only dereferenced in
// `Handle::into` and `Handle::delete`, which both check the `TypeId` first, so
// it is only ever used as the type it was created with.
unsafe impl Send for HandleMetadata {}
// SAFETY: Same invariants as the `Send` impl above.
unsafe impl Sync for HandleMetadata {}

impl HandleMetadata {
    pub fn of<T: 'static>(ptr: *mut T) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: any::type_name::<T>(),
            ptr: ptr.cast(),
        }
    }
}

static HANDLE_MEMORY: LazyLock<RwLock<HashMap<jlong, HandleMetadata>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Handle values are ids issued by this counter, not pointers: this fix
/// a previous problem where boxing a zero-sized type would yield a dangling
/// but aligned pointer that is shared by every allocation of that type,
/// so pointer values cannot be used as unique keys.
static NEXT_HANDLE_ID: AtomicU64 = AtomicU64::new(1);

impl Handle {
    pub fn from<T: Sized + 'static>(value: T) -> Self {
        let mut lock = HANDLE_MEMORY
            .write()
            .expect("Unable to acquire write lock for HANDLE_MEMORY");

        let ptr = Box::into_raw(Box::new(value));
        let handle = Self(NEXT_HANDLE_ID.fetch_add(1, Ordering::Relaxed) as jlong);
        lock.insert(handle.0, HandleMetadata::of::<T>(ptr));

        handle
    }

    pub fn into<T: Sized + 'static>(self) -> &'static mut T {
        let cast_type_name = any::type_name::<T>();
        match HANDLE_MEMORY
            .read()
            .expect("Unable to acquire read lock for HANDLE_MEMORY")
            .get(&self.0)
        {
            Some(metadata) => {
                if metadata.type_id != TypeId::of::<T>() {
                    panic!(
                        "Tried to cast an handle of type {} into {}",
                        metadata.type_name, cast_type_name
                    )
                }
                let ptr = metadata.ptr.cast::<T>();
                // SAFETY: `ptr` comes from `Box::into_raw` in `from` for this
                // exact `T` (enforced by the `TypeId` check above) and the
                // allocation stays alive while the handle is registered. The
                // registry does not enforce exclusivity: callers must not hold
                // two references derived from the same handle value at once,
                // nor use a reference after `delete` freed the allocation.
                unsafe { &mut *ptr }
            }
            None => panic!("Tried to cast an unknown handle in {}", cast_type_name),
        }
    }

    pub fn delete<T: Sized + 'static>(self) {
        let cast_type_name = any::type_name::<T>();
        let mut lock = HANDLE_MEMORY
            .write()
            .expect("Unable to acquire read lock for HANDLE_MEMORY");
        match lock.get(&self.0) {
            Some(metadata) => {
                if metadata.type_id != TypeId::of::<T>() {
                    panic!(
                        "Tried to cast an handle of type {} into {}",
                        metadata.type_name, cast_type_name
                    )
                }
                let ptr = metadata.ptr;
                lock.remove(&self.0);
                if panic::catch_unwind(|| {
                    // SAFETY: `ptr` comes from `Box::into_raw` in `from` for
                    // this exact `T` (enforced by the `TypeId` check above), and
                    // the entry was removed from the registry, so no new
                    // references can be created for it. References handed out by
                    // earlier `into` calls are not tracked and must not be used
                    // after this call. The pointer is captured as `*mut ()` so
                    // the closure stays `UnwindSafe` for any `T`.
                    unsafe { Box::from_raw(ptr.cast::<T>()) }
                })
                .is_err()
                {
                    println!("Unable to deallocate an handle of type {}", cast_type_name);
                }
            }
            None => panic!("Tried to cast an unknown handle in {}", cast_type_name),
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
        let data = TestStruct;
        let handle = Handle::from(data);
        handle.into::<TestStruct>();
    }

    #[test]
    #[serial]
    fn should_not_collide_on_zst_handles() {
        HANDLE_MEMORY.clear_poison();
        let handle_a = Handle::from(TestStruct);
        let handle_b = Handle::from(OtherTestStruct);
        assert_ne!(handle_a.raw(), handle_b.raw());
        handle_a.into::<TestStruct>();
        handle_b.into::<OtherTestStruct>();
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_on_unknown_handle() {
        HANDLE_MEMORY.clear_poison();
        let handle = Handle::from_raw(0);
        handle.into::<TestStruct>();
    }

    #[test]
    #[serial]
    #[should_panic]
    fn should_panic_on_miss_typed_handle() {
        HANDLE_MEMORY.clear_poison();
        let data = TestStruct;
        let handle = Handle::from(data);
        handle.into::<OtherTestStruct>();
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
        let data = TestStruct;
        let handle = Handle::from(data);
        handle.delete::<OtherTestStruct>();
    }
}
