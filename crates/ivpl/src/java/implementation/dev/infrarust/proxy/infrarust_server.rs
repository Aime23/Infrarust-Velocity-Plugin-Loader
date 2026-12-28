use std::{ops::Deref, sync::Arc};

use infrarust_api::{plugin::PluginContext, prelude::EventBusExt};
use ivpl_java_binding::util::optional::Optional;
use jni::{
    bind_java_type,
    objects::{JCollection, JObject, JObjectArray, JString, JValue},
    sys::{jboolean, jint},
};

use crate::{
    handle::Handle,
    java::{
        ToJni, ToJniArray,
        generated::dev::infrarust::{
            command::InfrarustCommandManager,
            event::InfrarustEventManager,
            plugin::InfrarustPluginManager,
            proxy::{
                InfrarustPlayer, InfrarustServer, InfrarustServerAPI,
                InfrarustServerNativeInterface, server::InfrarustRegisteredServer,
            },
            scheduler::InfrarustScheduler,
        },
        handle::{
            ConfigServiceHandle, NewTypeHandle, PlayerRegistryHandle, PluginContextHandle,
            RuntimeHandle,
        },
        implementation::dev::infrarust::event::infrarust_event_manager,
    },
};

impl InfrarustServerNativeInterface for InfrarustServerAPI {
    type Error = jni::errors::Error;

    fn native_get_player_by_name<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        name: ::jni::objects::JString<'local>,
    ) -> ::std::result::Result<Optional<'local>, Self::Error> {
        let context = this.plugin_context_handle(env)?.into_instance();

        let name_str: String = name.to_string();
        return context.player_registry().get_player(&name_str).to_jni(env);
    }

    fn native_get_player_by_uuid<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        uuid_1: ::jni::sys::jlong,
        uuid_2: ::jni::sys::jlong,
    ) -> ::std::result::Result<Optional<'local>, Self::Error> {
        let context = this.plugin_context_handle(env)?.into_instance();

        let uuid = uuid::Uuid::from_u64_pair(uuid_1 as u64, uuid_2 as u64);
        return context
            .player_registry()
            .get_player_by_uuid(&uuid)
            .to_jni(env);
    }

    fn native_get_all_players<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
    ) -> ::std::result::Result<JObjectArray<'local, InfrarustPlayer<'local>>, Self::Error> {
        let context = this.plugin_context_handle(env)?.into_instance();

        let players = context.player_registry().get_all_players();
        players.to_jni(env)
    }

    fn native_match_player<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        name: ::jni::objects::JString<'local>,
    ) -> ::std::result::Result<JObjectArray<'local, InfrarustPlayer<'local>>, Self::Error> {
        let pattern = name.to_string();
        let context = this.plugin_context_handle(env)?.into_instance();

        let players: Vec<Arc<dyn infrarust_api::player::Player>> = context
            .player_registry()
            .get_all_players()
            .into_iter()
            .filter(|v| v.profile().username.starts_with(&pattern))
            .collect();
        players.to_jni(env)
    }

    fn native_get_player_count<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
    ) -> ::std::result::Result<jint, Self::Error> {
        let context = this.plugin_context_handle(env)?.into_instance();

        let count = context.player_registry().online_count() as jint;
        Ok(count)
    }

    fn native_get_server<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        server_name: ::jni::objects::JString<'local>,
    ) -> ::std::result::Result<Optional<'local>, Self::Error> {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let servers = plugin_context.server_manager().get_all_servers();
        let server_name_rs = server_name.to_string().to_lowercase();
        if let Some(matched) = servers
            .iter()
            .find(|(id, state)| id.to_string().eq(&server_name_rs))
        {
            let registered_server = InfrarustRegisteredServer::new(
                env,
                PlayerRegistryHandle::from_instance(Box::new(
                    plugin_context.player_registry().clone(),
                )),
                ConfigServiceHandle::from_instance(Box::new(
                    plugin_context.config_service().clone(),
                )),
                server_name,
            )?;
            return Optional::of(env, registered_server);
        }
        Optional::empty(env)
    }

    fn native_get_all_servers<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
    ) -> ::std::result::Result<JObjectArray<'local, InfrarustRegisteredServer<'local>>, Self::Error>
    {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();

        let servers = plugin_context.server_manager().get_all_servers();
        let mut servers_obj: Vec<InfrarustRegisteredServer> = Vec::with_capacity(servers.len());
        for (server_id, _) in servers.into_iter() {
            let server_name = JString::from_str(env, server_id.as_str())?;
            servers_obj.push(InfrarustRegisteredServer::new(
                env,
                PlayerRegistryHandle::from_instance(Box::new(
                    plugin_context.player_registry().clone(),
                )),
                ConfigServiceHandle::from_instance(Box::new(
                    plugin_context.config_service().clone(),
                )),
                server_name,
            )?);
        }
        servers_obj.to_jni(env)
    }

    fn native_shutdown<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        _component: crate::java::generated::net::kyori::adventure::text::Component<'local>,
    ) -> Result<(), Self::Error> {
        let context = this.plugin_context_handle(env)?.into_instance();

        // Trigger proxy shutdown
        let token = context.proxy_shutdown();
        token.cancel();
        Ok(())
    }

    fn native_finalize<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        plugin_context_handle: PluginContextHandle,
        tokio_handle: RuntimeHandle,
    ) -> Result<(), Self::Error> {
        plugin_context_handle.delete_handle();
        tokio_handle.delete_handle();
        Ok(())
    }

    fn native_get_event_manager<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        arg0: PluginContextHandle,
        plugin_manager: InfrarustPluginManager,
    ) -> ::std::result::Result<
        crate::java::generated::dev::infrarust::event::InfrarustEventManager<'local>,
        Self::Error,
    > {
        let plugin_context_handle =
            PluginContextHandle::from_instance(arg0.into_instance().clone());
        InfrarustEventManager::new(env, plugin_context_handle, plugin_manager)
    }

    fn native_get_scheduler<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        arg0: PluginContextHandle,
        server: InfrarustServer<'local>,
    ) -> ::std::result::Result<
        crate::java::generated::dev::infrarust::scheduler::InfrarustScheduler<'local>,
        Self::Error,
    > {
        let plugin_context_handle =
            PluginContextHandle::from_instance(arg0.into_instance().clone());
        InfrarustScheduler::new(env, plugin_context_handle, server)
    }

    fn native_match_server<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
        server_name: ::jni::objects::JString<'local>,
    ) -> ::std::result::Result<
        ::jni::objects::JObjectArray<
            'local,
            crate::java::generated::dev::infrarust::proxy::server::InfrarustRegisteredServer<
                'local,
            >,
        >,
        Self::Error,
    > {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        let servers = plugin_context.server_manager().get_all_servers();
        let server_name = server_name.to_string().to_lowercase();
        let matched = servers
            .iter()
            .filter(|(id, state)| id.to_string().to_lowercase().contains(&server_name));

        let mut servers_obj: Vec<InfrarustRegisteredServer> = Vec::with_capacity(servers.len());
        for (server_id, _) in matched.into_iter() {
            let server_name = JString::from_str(env, server_id.as_str())?;
            servers_obj.push(InfrarustRegisteredServer::new(
                env,
                PlayerRegistryHandle::from_instance(Box::new(
                    plugin_context.player_registry().clone(),
                )),
                ConfigServiceHandle::from_instance(Box::new(
                    plugin_context.config_service().clone(),
                )),
                server_name,
            )?);
        }
        servers_obj.to_jni(env)
    }

    fn native_get_bound_address<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
    ) -> ::std::result::Result<
        ivpl_java_binding::net::inet_socket_address::InetSocketAddress<'local>,
        Self::Error,
    > {
        let plugin_context = this.plugin_context_handle(env)?.into_instance();
        plugin_context.proxy_info().bind.to_jni(env)
    }

    fn native_get_command_manager<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        arg0: crate::java::handle::PluginContextHandle,
        arg1: crate::java::generated::dev::infrarust::proxy::InfrarustServer<'local>,
    ) -> ::std::result::Result<
        crate::java::generated::dev::infrarust::command::InfrarustCommandManager<'local>,
        Self::Error,
    > {
        let plugin_context_handle =
            PluginContextHandle::from_instance(arg0.into_instance().clone());
        InfrarustCommandManager::new(env, plugin_context_handle)
    }

    fn native_is_shutting_down<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustServer<'local>,
    ) -> ::std::result::Result<::jni::sys::jboolean, Self::Error> {
        let token = this
            .plugin_context_handle(env)?
            .into_instance()
            .proxy_shutdown();
        Ok(token.is_cancelled())
    }
}
