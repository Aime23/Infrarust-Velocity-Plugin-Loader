use std::{pin::Pin, time::Duration};

use infrarust_api::services::TaskHandle;
use ivpl_java_binding::util::uuid::UUID;
use jni::{Env, objects::JClass, refs::Weak, sys::JNIEnv, vm::JavaVM};
use tokio::runtime::Handle;

use crate::java::{
    ToJni, TryFromJni,
    generated::dev::infrarust::scheduler::{
        InfrarustScheduler, InfrarustSchedulerAPI, InfrarustSchedulerNativeInterface,
    },
    handle::{NewTypeHandle, PluginContextHandle, SchedulerServiceHandle},
};

impl InfrarustSchedulerNativeInterface for InfrarustSchedulerAPI {
    type Error = jni::errors::Error;

    fn clone_scheduler_service_handle<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustScheduler<'local>,
    ) -> ::std::result::Result<::jni::sys::jlong, Self::Error> {
        let scheduler_service_handle = SchedulerServiceHandle::from_instance(Box::new(
            this.plugin_context_handle(env)?.into_instance().scheduler(),
        ));
        Ok(scheduler_service_handle.into())
    }

    fn native_finalize<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> ::std::result::Result<(), Self::Error> {
        plugin_context_handle.delete_handle();
        Ok(())
    }

    fn native_register_task<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustScheduler<'local>,
        uuid: ivpl_java_binding::util::uuid::UUID<'local>,
        delay: ::jni::sys::jlong,
        repeat: ::jni::sys::jlong,
    ) -> ::std::result::Result<::jni::sys::jlong, Self::Error> {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let scheduler = plugin_context.scheduler();
        let server = this.server(env)?;
        let tokio_handle = server.runtime_handle(env)?.into_instance();

        let uuid = uuid::Uuid::try_from_jni(env, uuid)?;

        let task: Box<
            (
                dyn Fn() -> Pin<Box<(dyn std::future::Future<Output = ()> + Send + 'static)>>
                    + Send
                    + Sync
                    + 'static
            ),
        > = {
            let global_ref = std::sync::Arc::new(env.new_weak_ref(this)?);
            Box::new(move || {
                let global_ref = std::sync::Arc::clone(&global_ref);
                Box::pin(async move {
                    let _ = Self::handle_task(uuid, &global_ref);
                })
            })
        };

        let _guard = tokio_handle.enter();
        let handle = match (delay, repeat) {
            (0, 1..) => scheduler.repeat(Duration::from_millis(repeat as u64), None, task),
            (1.., 0) => scheduler.delay(Duration::from_millis(delay as u64), task),
            (1.., 1..) => scheduler.repeat(
                Duration::from_millis(repeat as u64),
                Some(Duration::from_millis(delay as u64)),
                task,
            ),
            (_, _) => scheduler.delay(Duration::from_millis(0), task),
        };

        Ok(i64::from_le_bytes(handle.as_u64().to_le_bytes()))
    }

    fn native_unregister_task<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustScheduler<'local>,
        arg0: ::jni::sys::jlong,
    ) -> ::std::result::Result<(), Self::Error> {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let scheduler = plugin_context.scheduler();
        scheduler.cancel(TaskHandle::new(arg0 as u64));
        Ok(())
    }
}

impl InfrarustSchedulerAPI {
    fn handle_task(
        uuid: uuid::Uuid,
        this: &Weak<InfrarustScheduler<'static>>,
    ) -> ::std::result::Result<(), jni::errors::Error> {
        let jvm = JavaVM::singleton()?;
        jvm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let this = this
                .upgrade_local(env)?
                .ok_or(jni::errors::Error::ObjectFreed)?;
            let uuid = uuid.to_jni(env)?;
            this.fire_task(env, uuid)?;
            Ok(())
        })
    }
}
