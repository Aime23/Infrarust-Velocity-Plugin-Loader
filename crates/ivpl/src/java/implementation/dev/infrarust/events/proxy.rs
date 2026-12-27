use ivpl_java_binding::{net::inet_socket_address::InetSocketAddress, util::array_list::ArrayList};
use jni::{
    objects::{JList, JString},
    refs::Reference,
};

use crate::java::{
    ToJni, TryFromJni,
    generated::{
        com::velocitypowered::api::{
            event::proxy::{
                ProxyInitializeEvent, ProxyPingEvent, ProxyReloadEvent, ProxyShutdownEvent,
            },
            network::{HandshakeIntent, ProtocolState},
            proxy::server::{
                ServerPing, ServerPingPlayers, ServerPingSamplePlayer, ServerPingVersion,
            },
            util::Favicon,
        },
        dev::infrarust::proxy::InfrarustInboundConnection,
    },
    handle::PluginContextHandle,
    implementation::dev::infrarust::events::{
        ApplyEventResult, TryFromInfrarustEvent, TryFromInfrarustEventError,
    },
};

// ProxyInitializeEvent
impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ProxyInitializeEvent>
    for ProxyInitializeEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ProxyInitializeEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let pre_login_event =
            ProxyInitializeEvent::new(env).map_err(TryFromInfrarustEventError::Java)?;
        Ok(pre_login_event)
    }
}

// ProxyShutdownEvent
impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ProxyShutdownEvent>
    for ProxyShutdownEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ProxyShutdownEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let proxy_shutdown_event =
            ProxyShutdownEvent::new(env).map_err(TryFromInfrarustEventError::Java)?;
        Ok(proxy_shutdown_event)
    }
}

// ProxyReloadEvent
impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ConfigReloadEvent>
    for ProxyReloadEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ConfigReloadEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        // Partial bridge: the infrarust ConfigReloadEvent's provider/added/removed/updated
        // server lists have no equivalent on Velocity's ProxyReloadEvent and are dropped.
        let proxy_reload_event =
            ProxyReloadEvent::new(env).map_err(TryFromInfrarustEventError::Java)?;
        Ok(proxy_reload_event)
    }
}

// ProxyPingEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ProxyPingEvent>
    for ProxyPingEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ProxyPingEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        // A server list ping always happens in the STATUS protocol state with a
        // STATUS handshake intent. The `legacy` flag and `server` id have no
        // equivalent on Velocity's InboundConnection/ProxyPingEvent and are dropped.
        let remote_addr = value
            .remote_addr
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_version = value
            .protocol_version
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_state =
            ProtocolState::STATUS(env).map_err(TryFromInfrarustEventError::Java)?;
        let handshake_intent =
            HandshakeIntent::STATUS(env).map_err(TryFromInfrarustEventError::Java)?;

        let inbound_connection = match &value.virtual_host {
            Some(virtual_host) => {
                let raw_virtual_host = virtual_host
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                // Split an optional :port suffix; the address defaults to port 0.
                let (host, port) = match virtual_host.rsplit_once(':') {
                    Some((host, port)) => (host, port.parse::<i32>().unwrap_or(0)),
                    None => (virtual_host.as_str(), 0),
                };
                let host = host.to_jni(env).map_err(TryFromInfrarustEventError::Java)?;
                let virtual_host_addr = InetSocketAddress::new(env, host, port)
                    .map_err(TryFromInfrarustEventError::Java)?;
                InfrarustInboundConnection::new6(
                    env,
                    remote_addr,
                    virtual_host_addr,
                    raw_virtual_host,
                    protocol_version,
                    protocol_state,
                    handshake_intent,
                )
                .map_err(TryFromInfrarustEventError::Java)?
            }
            None => InfrarustInboundConnection::new(
                env,
                remote_addr,
                protocol_version,
                protocol_state,
                handshake_intent,
            )
            .map_err(TryFromInfrarustEventError::Java)?,
        };

        // Build the ServerPing from the infrarust PingResponse.
        let response = &value.response;

        let version_name = response
            .version_name
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let version = ServerPingVersion::new(env, response.protocol_version.raw(), version_name)
            .map_err(TryFromInfrarustEventError::Java)?;

        let sample = ArrayList::new(env).map_err(TryFromInfrarustEventError::Java)?;
        for (name, uuid) in &response.player_sample {
            let name = name
                .clone()
                .to_jni(env)
                .map_err(TryFromInfrarustEventError::Java)?;
            let uuid = (*uuid)
                .to_jni(env)
                .map_err(TryFromInfrarustEventError::Java)?;
            let sample_player = ServerPingSamplePlayer::new(env, name, uuid)
                .map_err(TryFromInfrarustEventError::Java)?;
            sample
                .add(env, sample_player)
                .map_err(TryFromInfrarustEventError::Java)?;
        }
        let sample = JList::cast_local(env, sample).map_err(TryFromInfrarustEventError::Java)?;

        let players =
            ServerPingPlayers::new(env, response.online_players, response.max_players, sample)
                .map_err(TryFromInfrarustEventError::Java)?;

        let description = response
            .description
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        // Both infrarust and Velocity store the favicon as a full
        // "data:image/png;base64,..." URI string, so it passes through as-is.
        let favicon = match &response.favicon {
            Some(favicon) => {
                let favicon = favicon
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                Favicon::new(env, favicon).map_err(TryFromInfrarustEventError::Java)?
            }
            None => Favicon::null(),
        };

        let server_ping = ServerPing::new(env, version, players, description, favicon)
            .map_err(TryFromInfrarustEventError::Java)?;

        let event = ProxyPingEvent::new(env, inbound_connection, server_ping)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::ProxyPingEvent>
    for ProxyPingEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::ProxyPingEvent,
    ) -> jni::errors::Result<()> {
        // Velocity's GenericResult (allow/deny) has no equivalent on the infrarust
        // ProxyPingEvent, which only exposes a mutable response. Only the ServerPing
        // (which plugins may have replaced via setPing) is read back.
        let ping = self.get_ping(env)?;

        let description = ping.get_description_component(env)?;
        event.response.description =
            infrarust_api::types::Component::try_from_jni(env, description)?;

        let version = ping.get_version(env)?;
        event.response.protocol_version =
            infrarust_api::types::ProtocolVersion::new(version.get_protocol(env)?);
        let version_name = version.get_name(env)?;
        event.response.version_name = version_name.try_to_string(env)?;

        let players = ping.get_players(env)?;
        let players = Option::<ServerPingPlayers>::try_from_jni(env, players)?;
        if let Some(players) = players {
            event.response.online_players = players.get_online(env)?;
            event.response.max_players = players.get_max(env)?;

            let sample = players.get_sample(env)?;
            let size = sample.size(env)?;
            let mut player_sample = Vec::with_capacity(size as usize);
            for i in 0..size {
                let obj = sample.get(env, i)?;
                let sample_player = ServerPingSamplePlayer::cast_local(env, obj)?;
                let name = sample_player.get_name(env)?;
                let name = name.try_to_string(env)?;
                let uuid = sample_player.get_id(env)?;
                let uuid = uuid::Uuid::try_from_jni(env, uuid)?;
                player_sample.push((name, uuid));
            }
            event.response.player_sample = player_sample;
        }

        let favicon = ping.get_favicon(env)?;
        let favicon = Option::<Favicon>::try_from_jni(env, favicon)?;
        event.response.favicon = match favicon {
            Some(favicon) => {
                let base64 = favicon.get_base64url(env)?;
                Some(base64.try_to_string(env)?)
            }
            None => None,
        };

        Ok(())
    }
}
