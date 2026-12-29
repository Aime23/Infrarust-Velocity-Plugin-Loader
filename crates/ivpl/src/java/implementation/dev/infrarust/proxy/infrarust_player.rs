use std::sync::Arc;

use infrarust_api::types::Component;
use ivpl_java_binding::{
    net::inet_socket_address::InetSocketAddress,
    util::{optional::Optional, uuid::UUID},
};
use jni::{bind_java_type, objects::JString};

use crate::{
    handle::Handle,
    java::{
        ToJni, TryFromJni,
        generated::{
            com::velocitypowered::api::{event::permission, network::ProtocolVersion},
            dev::infrarust::proxy::{
                InfrarustPlayer, InfrarustPlayerAPI, InfrarustPlayerNativeInterface,
            },
        },
        handle::{NewTypeHandle, PlayerHandle, RuntimeHandle},
        implementation::dev::infrarust::events::player,
    },
};

impl InfrarustPlayerNativeInterface for InfrarustPlayerAPI {
    type Error = jni::errors::Error;

    fn native_disconnect<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
        component: crate::java::generated::net::kyori::adventure::text::Component<'local>,
    ) -> ::std::result::Result<(), Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        let tokio_handle = this.tokio_handle(env)?.into_instance();
        let message = Component::try_from_jni(env, component)?;
        tokio_handle.block_on(async {
            player.disconnect(message).await;
        });
        Ok(())
    }

    fn native_finalize<'local>(
        env: &mut ::jni::Env<'local>,
        class: ::jni::objects::JClass<'local>,
        player_handle: PlayerHandle,
        tokio_handle: RuntimeHandle,
    ) -> ::std::result::Result<(), Self::Error> {
        player_handle.delete_handle();
        tokio_handle.delete_handle();
        Ok(())
    }

    fn native_get_current_server<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<Optional<'local>, Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        player.current_server().map(|v| v.to_string()).to_jni(env)
    }

    fn native_get_unique_id<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> Result<UUID<'local>, jni::errors::Error> {
        let player = this.player_handle(env)?.into_instance();
        player.profile().uuid.to_jni(env)
    }

    fn native_get_username<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<::jni::objects::JString<'local>, Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        let username = player.profile().username.clone();
        JString::from_str(env, username)
    }

    fn native_send_message<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
        arg1: crate::java::generated::net::kyori::adventure::text::Component<'local>,
    ) -> ::std::result::Result<(), Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        let message = Component::try_from_jni(env, arg1)?;
        player.send_message(message);
        Ok(())
    }

    fn native_get_session_id<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<ivpl_java_binding::util::uuid::UUID<'local>, Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        uuid::Uuid::from_u128(player.id().as_u64() as u128).to_jni(env)
    }

    fn native_get_protocol_version<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<ProtocolVersion<'local>, Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        player.protocol_version().to_jni(env)
    }

    fn native_is_active<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<::jni::sys::jboolean, Self::Error> {
        Ok(this.player_handle(env)?.into_instance().is_connected())
    }

    fn native_get_raw_virtual_host<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<::jni::objects::JString<'local>, Self::Error> {
        match this.player_handle(env)?.into_instance().virtual_host() {
            Some(virtual_host) => virtual_host.to_jni(env),
            None => Ok(JString::null()),
        }
    }

    fn native_get_virtual_host<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<
        ivpl_java_binding::net::inet_socket_address::InetSocketAddress<'local>,
        Self::Error,
    > {
        match this.player_handle(env)?.into_instance().virtual_host() {
            Some(virtual_host) => {
                let (virtual_host, port) = match virtual_host.rsplit_once(':') {
                    Some((virtual_host, port)) => (virtual_host, port.parse().unwrap_or(0)),
                    None => (virtual_host.as_str(), 0),
                };
                let virtual_host = virtual_host.to_jni(env)?;
                InetSocketAddress::new(env, virtual_host, port)
            }
            None => Ok(InetSocketAddress::null()),
        }
    }

    fn native_get_remote_address<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
    ) -> ::std::result::Result<
        ivpl_java_binding::net::inet_socket_address::InetSocketAddress<'local>,
        Self::Error,
    > {
        let player = this.player_handle(env)?.into_instance();
        player.remote_addr().to_jni(env)
    }

    fn native_get_permission_value<'local>(
        env: &mut ::jni::Env<'local>,
        this: InfrarustPlayer<'local>,
        permission: ::jni::objects::JString<'local>,
    ) -> ::std::result::Result<::jni::sys::jboolean, Self::Error> {
        let player = this.player_handle(env)?.into_instance();
        let permission = &permission.to_string();
        Ok(player.has_permission(permission))
    }
}

impl<'local> ToJni<'local> for Arc<dyn infrarust_api::player::Player> {
    type Kind = InfrarustPlayer<'local>;
    fn to_jni(self, env: &mut jni::Env<'local>) -> Result<Self::Kind, jni::errors::Error> {
        let handle = PlayerHandle::from_instance(Box::new(self.clone()));
        let tokio_handle = tokio::runtime::Handle::current();
        let tokio_handle = RuntimeHandle::from_instance(Box::new(tokio_handle));

        InfrarustPlayer::new(env, handle, tokio_handle)
    }
}
