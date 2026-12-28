use infrarust_api::{command::CommandSpec, plugin::PluginDependency};

use crate::java::{
    generated::{
        com,
        dev::infrarust::command::{
            InfrarustCommandManager, InfrarustCommandManagerAPI,
            InfrarustCommandManagerNativeInterface,
        },
    },
    handle::{NewTypeHandle, PluginContextHandle},
};

impl InfrarustCommandManagerNativeInterface for InfrarustCommandManagerAPI {
    type Error = jni::errors::Error;

    fn native_register<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustCommandManager<'local>,
        meta: crate::java::generated::com::velocitypowered::api::command::CommandMeta<'local>,
        command: crate::java::generated::com::velocitypowered::api::command::Command<'local>,
    ) -> ::std::result::Result<(), Self::Error> {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let command_manager = plugin_context.command_manager();

        let name = meta.name(env)?;
        let aliases = meta.aliases(env)?;
        let aliases: Vec<&str> = aliases.iter().map(|x| &**x).collect();
        let handler = command.into_command_handler(env)?;
        let specs = CommandSpec::new(&name).aliases(aliases); // TODO: Add description and usage
        command_manager.register(specs, Box::new(handler));
        Ok(())
    }

    fn native_unregister<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustCommandManager<'local>,
        meta: crate::java::generated::com::velocitypowered::api::command::CommandMeta<'local>,
    ) -> ::std::result::Result<(), Self::Error> {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let command_manager = plugin_context.command_manager();

        let name = meta.name(env)?;
        command_manager.unregister(&name);
        Ok(())
    }

    fn native_finalize<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> ::std::result::Result<(), Self::Error> {
        plugin_context_handle.delete_handle();
        Ok(())
    }
}
