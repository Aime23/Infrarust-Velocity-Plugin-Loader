use infrarust_api::{
    prelude::{ConfigService, PlayerRegistry},
    services::{config_service, player_registry},
    types::ServerId,
};
use ivpl_java_binding::{
    net::inet_socket_address::InetSocketAddress, util::concurrent::CompletableFuture,
};
use jni::objects::JString;

use crate::{
    handle::Handle,
    java::{
        ToJni,
        generated::{
            com::velocitypowered::api::proxy::server::ServerInfo,
            dev::infrarust::proxy::{
                InfrarustPlayer,
                server::{
                    InfrarustRegisteredServer, InfrarustRegisteredServerAPI,
                    InfrarustRegisteredServerNativeInterface,
                },
            },
        },
        handle::{ConfigServiceHandle, NewTypeHandle, PlayerRegistryHandle},
    },
};

impl InfrarustRegisteredServerNativeInterface for InfrarustRegisteredServerAPI {
    type Error = jni::errors::Error;

    fn native_get_server_info<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustRegisteredServer<'local>,
    ) -> ::std::result::Result<ServerInfo<'local>, Self::Error> {
        let config_service = this.config_service_handle(env)?.into_instance();
        let server_id = ServerId::new(this.server_id(env)?.to_string());

        if let Some(config) = config_service.get_server_config(&server_id) {
            let name = JString::from_str(env, server_id.as_str())?;
            let hostname = JString::from_str(env, &config.addresses[0].host)?;
            let address = InetSocketAddress::new(env, hostname, config.addresses[0].port as i32)?;
            return ServerInfo::new(env, name, address);
        }
        Ok(ServerInfo::null())
    }

    fn native_get_players_connected<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustRegisteredServer<'local>,
    ) -> ::std::result::Result<
        ::jni::objects::JObjectArray<'local, InfrarustPlayer<'local>>,
        Self::Error,
    > {
        let player_registry = this.player_registry_handle(env)?.into_instance();
        let server_id = ServerId::new(this.server_id(env)?.to_string());

        let players = player_registry.get_players_on_server(&server_id);
        players.to_jni(env)
    }

    fn native_ping<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustRegisteredServer<'local>,
        ping_options: ::jni::objects::JObject<'local>,
    ) -> Result<CompletableFuture<'local>, jni::errors::Error> {
        todo!()
    }

    fn native_finalize<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        player_registry_handle: PlayerRegistryHandle,
        config_service_handle: ConfigServiceHandle,
    ) -> ::std::result::Result<(), Self::Error> {
        player_registry_handle.delete_handle();
        config_service_handle.delete_handle();
        Ok(())
    }
}
