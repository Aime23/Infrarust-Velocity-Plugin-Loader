use infrarust_api::event::ResultedEvent;
use ivpl_java_binding::net::inet_socket_address::InetSocketAddress;
use jni::{
    objects::{JByteArray, JString},
    refs::Reference,
    sys::jint,
};

use crate::java::{
    ToJni, TryFromJni,
    generated::{
        com::velocitypowered::api::{
            event::{
                connection::{
                    ConnectionHandshakeEvent, DisconnectEvent, DisconnectEventLoginStatus,
                    LoginEvent, PluginMessageEvent, PostLoginEvent, PreLoginEvent,
                    PreTransferEvent,
                },
                player::{GameProfileRequestEvent, ServerConnectedEvent},
            },
            network::{HandshakeIntent, ProtocolState, ProtocolVersion},
            proxy::{Player, ServerConnection, server::RegisteredServer},
        },
        dev::infrarust::proxy::{
            InfrarustChannelIdentifier, InfrarustInboundConnection, InfrarustPlayer,
            InfrarustServer,
            server::{InfrarustRegisteredServer, InfrarustServerConnection},
        },
        net::kyori::adventure::text::Component,
    },
    handle::{
        ConfigServiceHandle, NewTypeHandle, PlayerHandle, PlayerRegistryHandle, PluginContextHandle,
    },
    implementation::dev::infrarust::{
        events::{ApplyEventResult, TryFromInfrarustEvent, TryFromInfrarustEventError, player},
        proxy::server::registered_server,
    },
};

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ServerConnectedEvent>
    for ServerConnectedEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ServerConnectedEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();
        let player = plugin_context
            .player_registry()
            .get_player_by_id(value.player_id())
            .ok_or(TryFromInfrarustEventError::MissingPlayer(value.player_id()))?;
        let player = player
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let player_registry =
            PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
        let config_service =
            ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));
        let server_id = value
            .server
            .to_string()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let registered_server =
            InfrarustRegisteredServer::new(env, player_registry, config_service, server_id)
                .map_err(TryFromInfrarustEventError::Java)?;

        let previous_server = match &value.previous_server {
            Some(previous_server) => {
                let player_registry =
                    PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
                let config_service =
                    ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));
                let server_id = previous_server
                    .to_string()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                InfrarustRegisteredServer::new(env, player_registry, config_service, server_id)
                    .map_err(TryFromInfrarustEventError::Java)?
            }
            None => InfrarustRegisteredServer::null(),
        };

        let server_connected_event =
            ServerConnectedEvent::new(env, player, registered_server, previous_server)
                .map_err(TryFromInfrarustEventError::Java)?;
        Ok(server_connected_event)
    }
}

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::DisconnectEvent>
    for DisconnectEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::DisconnectEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();
        let player = plugin_context
            .player_registry()
            .get_player_by_id(value.player_id())
            .ok_or(TryFromInfrarustEventError::MissingPlayer(value.player_id()))?;
        let player = player
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        // Mirror Velocity's own teardown logic (ConnectedPlayer#teardown): a session that
        // ended on its own reports SUCCESSFUL_LOGIN once the player reached a server and
        // PRE_SERVER_JOIN otherwise, while a session ended by the proxy reports
        // CANCELLED_BY_PROXY.
        let login_status = match &value.cause {
            infrarust_api::events::DisconnectCause::ClientQuit
            | infrarust_api::events::DisconnectCause::Shutdown => {
                if value.last_server.is_some() {
                    DisconnectEventLoginStatus::SUCCESSFUL_LOGIN(env)
                } else {
                    DisconnectEventLoginStatus::PRE_SERVER_JOIN(env)
                }
            }
            _ => DisconnectEventLoginStatus::CANCELLED_BY_PROXY(env),
        }
        .map_err(TryFromInfrarustEventError::Java)?;

        let disconnect_event = DisconnectEvent::new(env, player, login_status)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(disconnect_event)
    }
}

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PostLoginEvent>
    for PostLoginEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PostLoginEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();
        let player = plugin_context
            .player_registry()
            .get_player_by_id(value.player_id())
            .ok_or(TryFromInfrarustEventError::MissingPlayer(value.player_id()))?;

        let player = player
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        // let player = match player {
        //     Some(p) => p
        //         .to_jni(env)
        //         .map_err(|err| TryFromInfrarustEventError::Java(err))?,
        //     None => InfrarustPlayer::null(),
        // };

        let post_login_event =
            PostLoginEvent::new(env, player).map_err(TryFromInfrarustEventError::Java)?;
        Ok(post_login_event)
    }
}

// PreLoginEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PreLoginEvent>
    for PreLoginEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PreLoginEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        let username = JString::from_str(env, &value.profile.username)
            .map_err(TryFromInfrarustEventError::Java)?;
        let uuid = &value
            .profile
            .uuid
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let inet_socket_address = value
            .remote_addr
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_version = value
            .protocol_version
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_state = ProtocolState::LOGIN(env).map_err(TryFromInfrarustEventError::Java)?;
        let handshake_intent =
            HandshakeIntent::LOGIN(env).map_err(TryFromInfrarustEventError::Java)?;

        let inbound_connection = InfrarustInboundConnection::new(
            env,
            inet_socket_address,
            protocol_version,
            protocol_state,
            handshake_intent,
        )
        .map_err(TryFromInfrarustEventError::Java)?;

        let pre_login_event = PreLoginEvent::new3(env, inbound_connection, username, uuid)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(pre_login_event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::PreLoginEvent>
    for PreLoginEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::PreLoginEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;
        let is_disallowed = !result.is_allowed(env)?;
        let is_force_offline_mode = result.is_force_offline_mode(env)?;
        let is_force_online_mode = result.is_online_mode_allowed(env)?;

        if is_disallowed {
            let reason = result.get_reason_component(env)?;
            let reason = Option::<Component>::try_from_jni(env, reason)?;
            let reason = if let Some(value) = reason {
                infrarust_api::types::Component::try_from_jni(env, value)?
            } else {
                infrarust_api::types::Component::default()
            };
            event.deny(reason);
        } else if is_force_offline_mode {
            event.set_result(infrarust_api::events::PreLoginResult::ForceOffline);
        } else if is_force_online_mode {
            event.set_result(infrarust_api::events::PreLoginResult::ForceOnline);
        }
        Ok(())
    }
}

// LoginEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::LoginEvent>
    for LoginEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::LoginEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        // The player is not in the player registry yet at this point of the login.
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let login_event = LoginEvent::new(env, player).map_err(TryFromInfrarustEventError::Java)?;
        Ok(login_event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::LoginEvent> for LoginEvent<'local> {
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::LoginEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result(env)?;
        if !result.is_allowed(env)? {
            let reason = result.get_reason_component(env)?;
            let reason = Option::<Component>::try_from_jni(env, reason)?;
            let reason = if let Some(value) = reason {
                infrarust_api::types::Component::try_from_jni(env, value)?
            } else {
                infrarust_api::types::Component::default()
            };
            event.set_result(infrarust_api::events::LoginResult::Denied { reason });
        }
        Ok(())
    }
}

// PreTransferEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PreTransferEvent>
    for PreTransferEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PreTransferEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        // The origin (TransferOrigin) has no equivalent on Velocity's PreTransferEvent and is dropped.
        let host = value
            .host
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let address = InetSocketAddress::new(env, host, value.port as jint)
            .map_err(TryFromInfrarustEventError::Java)?;

        let pre_transfer_event = PreTransferEvent::new(env, player, address)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(pre_transfer_event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::PreTransferEvent>
    for PreTransferEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::PreTransferEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;
        if result.is_allowed(env)? {
            let address = result.address(env)?;
            if !address.is_null() {
                let host = address.get_host_string(env)?;
                let host = host.try_to_string(env)?;
                let port = address.get_port(env)?;
                event.set_result(infrarust_api::events::PreTransferResult::Redirect {
                    host,
                    port: port as u16,
                });
            }
        } else {
            // Velocity's TransferResult.denied() carries no reason, so a default Component is used.
            event.set_result(infrarust_api::events::PreTransferResult::Denied {
                reason: infrarust_api::types::Component::default(),
            });
        }
        Ok(())
    }
}

// ConnectionHandshakeEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ConnectionHandshakeEvent>
    for ConnectionHandshakeEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ConnectionHandshakeEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        // Partial async bridge: Velocity's ConnectionHandshakeEvent has no result and is
        // fired asynchronously, so the infrarust ConnectionHandshakeResult stays at its
        // default Allow. Velocity plugins cannot deny, drop or hand off the handshake
        // through this event.
        // virtual_host, raw_host, port, legacy and server have no equivalent on this bridge
        // and are dropped (the 4-arg InfrarustInboundConnection ctor passes a null virtual host).
        let remote_addr = value
            .remote_addr
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_version =
            ProtocolVersion::get_protocol_version(env, value.protocol_version.raw())
                .map_err(TryFromInfrarustEventError::Java)?;
        // Velocity's ProtocolState has no TRANSFER variant: a LOGIN or TRANSFER intent moves
        // the connection into the LOGIN state, only a STATUS intent goes to the STATUS state.
        // The wildcard also covers future HandshakeIntent variants (the enum is
        // #[non_exhaustive]).
        let protocol_state = match value.intent {
            infrarust_api::events::HandshakeIntent::Status => ProtocolState::STATUS(env),
            _ => ProtocolState::LOGIN(env),
        }
        .map_err(TryFromInfrarustEventError::Java)?;
        let handshake_intent = match value.intent {
            infrarust_api::events::HandshakeIntent::Status => HandshakeIntent::STATUS(env),
            infrarust_api::events::HandshakeIntent::Transfer => HandshakeIntent::TRANSFER(env),
            _ => HandshakeIntent::LOGIN(env),
        }
        .map_err(TryFromInfrarustEventError::Java)?;

        let inbound_connection = InfrarustInboundConnection::new(
            env,
            remote_addr,
            protocol_version,
            protocol_state,
            handshake_intent,
        )
        .map_err(TryFromInfrarustEventError::Java)?;

        // The generated wrappers are not Clone, so the intent is built a second time for the event.
        let event_intent = match value.intent {
            infrarust_api::events::HandshakeIntent::Status => HandshakeIntent::STATUS(env),
            infrarust_api::events::HandshakeIntent::Transfer => HandshakeIntent::TRANSFER(env),
            _ => HandshakeIntent::LOGIN(env),
        }
        .map_err(TryFromInfrarustEventError::Java)?;

        let connection_handshake_event =
            ConnectionHandshakeEvent::new2(env, inbound_connection, event_intent)
                .map_err(TryFromInfrarustEventError::Java)?;
        Ok(connection_handshake_event)
    }
}

// PluginMessageEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PluginMessageEvent>
    for PluginMessageEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PluginMessageEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        // Channel identifier from the raw wire name.
        let raw_channel = value
            .raw_channel
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let identifier = InfrarustChannelIdentifier::new(env, raw_channel)
            .map_err(TryFromInfrarustEventError::Java)?;

        // Payload as a Java byte array.
        let data =
            JByteArray::new(env, value.data.len()).map_err(TryFromInfrarustEventError::Java)?;
        let data_vec: Vec<i8> = value.data.iter().map(|b| *b as i8).collect();
        data.set_region(env, 0, &data_vec)
            .map_err(TryFromInfrarustEventError::Java)?;

        let event = match &value.source {
            infrarust_api::messaging::Endpoint::Client => {
                // Client -> backend: source is the player, target is the server connection.
                let player_obj = value
                    .player
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let player: Player = player_obj.into();

                match value.player.current_server() {
                    Some(server_id) => {
                        let player_registry = PlayerRegistryHandle::from_instance(Box::new(
                            plugin_context.player_registry(),
                        ));
                        let config_service = ConfigServiceHandle::from_instance(Box::new(
                            plugin_context.config_service(),
                        ));
                        let server_id_str = server_id
                            .to_string()
                            .to_jni(env)
                            .map_err(TryFromInfrarustEventError::Java)?;
                        let reg_server = InfrarustRegisteredServer::new(
                            env,
                            player_registry,
                            config_service,
                            server_id_str,
                        )
                        .map_err(TryFromInfrarustEventError::Java)?;
                        let reg_server: RegisteredServer = reg_server.into();

                        let conn = InfrarustServerConnection::new(env, &reg_server, &player)
                            .map_err(TryFromInfrarustEventError::Java)?;
                        let conn: ServerConnection = conn.into();

                        PluginMessageEvent::new(env, &player, &conn, &identifier, &data)
                    }
                    None => {
                        // The player has no current backend server; the proxy itself is the
                        // effective target, so the player is used on both sides.
                        PluginMessageEvent::new(env, &player, &player, &identifier, &data)
                    }
                }
            }
            infrarust_api::messaging::Endpoint::Backend(server_id) => {
                // Backend -> client: source is the server connection, target is the player.
                let player_registry =
                    PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
                let config_service =
                    ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));
                let server_id_str = server_id
                    .to_string()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let reg_server = InfrarustRegisteredServer::new(
                    env,
                    player_registry,
                    config_service,
                    server_id_str,
                )
                .map_err(TryFromInfrarustEventError::Java)?;
                let reg_server: RegisteredServer = reg_server.into();

                let player_obj = value
                    .player
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let player: Player = player_obj.into();

                let conn = InfrarustServerConnection::new(env, &reg_server, &player)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let conn: ServerConnection = conn.into();

                PluginMessageEvent::new(env, &conn, &player, &identifier, &data)
            }
            // Endpoint is #[non_exhaustive]; future variants fall back to player-to-player.
            _ => {
                let player_obj = value
                    .player
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let player: Player = player_obj.into();
                PluginMessageEvent::new(env, &player, &player, &identifier, &data)
            }
        }
        .map_err(TryFromInfrarustEventError::Java)?;

        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::PluginMessageEvent>
    for PluginMessageEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::PluginMessageEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;
        if !result.is_allowed(env)? {
            // Velocity's ForwardResult.handled() maps to infrarust's Handled.
            event.handled();
        }
        // forward() leaves the default Forward result untouched.
        // Velocity's ForwardResult has no "replace payload" concept, so
        // PluginMessageResult::Replace cannot be expressed through this bridge.
        // The phase (Configuration/Play) has no equivalent on Velocity's event and is dropped.
        Ok(())
    }
}

// GameProfileRequestEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::GameProfileRequestEvent>
    for GameProfileRequestEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::GameProfileRequestEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        // virtual_host has no equivalent on the 4-arg InfrarustInboundConnection
        // constructor and is dropped (same as the PreLoginEvent bridge).
        let remote_addr = value
            .remote_addr
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_version = value
            .protocol_version
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let protocol_state = ProtocolState::LOGIN(env).map_err(TryFromInfrarustEventError::Java)?;
        let handshake_intent =
            HandshakeIntent::LOGIN(env).map_err(TryFromInfrarustEventError::Java)?;

        let inbound_connection = InfrarustInboundConnection::new(
            env,
            remote_addr,
            protocol_version,
            protocol_state,
            handshake_intent,
        )
        .map_err(TryFromInfrarustEventError::Java)?;

        let original_profile = value
            .original()
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let event = GameProfileRequestEvent::new(
            env,
            inbound_connection,
            original_profile,
            value.online_mode,
        )
        .map_err(TryFromInfrarustEventError::Java)?;

        // If a prior infrarust listener already modified the profile, surface the
        // current profile to Velocity plugins via setGameProfile.
        if value.is_modified() {
            let current_profile = value
                .profile
                .clone()
                .to_jni(env)
                .map_err(TryFromInfrarustEventError::Java)?;
            event
                .set_game_profile(env, current_profile)
                .map_err(TryFromInfrarustEventError::Java)?;
        }

        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::GameProfileRequestEvent>
    for GameProfileRequestEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::GameProfileRequestEvent,
    ) -> jni::errors::Result<()> {
        let profile = self.get_game_profile(env)?;
        let profile = infrarust_api::types::GameProfile::try_from_jni(env, profile)?;
        // Velocity's getGameProfile() returns the original profile when no plugin
        // called setGameProfile, so this is a no-op unless a plugin changed it.
        // A plugin calling setGameProfile(null) resets to the original profile.
        if profile != *event.original() {
            event.profile = profile;
        }
        // Velocity's GameProfileRequestEvent has no deny mechanism, so the
        // infrarust denied state cannot be controlled from Velocity plugins.
        Ok(())
    }
}
