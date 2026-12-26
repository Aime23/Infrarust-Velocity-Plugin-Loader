use infrarust_api::{event::ResultedEvent, types::ServerId};
use ivpl_java_binding::util::array_list::ArrayList;
use ivpl_java_binding::util::uuid::UUID;
use jni::{objects::{JList, JString}, refs::Reference};

use crate::java::{
    ToJni, TryFromJni,
    generated::{
        com::velocitypowered::api::{
            event::player::{
                KickedFromServerEvent, KickedFromServerEventDisconnectPlayer,
                KickedFromServerEventNotify, KickedFromServerEventRedirectPlayer,
                KickedFromServerEventServerKickResult, PlayerChatEvent, PlayerChatEventChatResult,
                PlayerChannelRegisterEvent, PlayerClientBrandEvent, PlayerChooseInitialServerEvent,
                PlayerResourcePackStatusEvent, PlayerResourcePackStatusEventStatus,
                PlayerSettingsChangedEvent, ServerPostConnectEvent, ServerPreConnectEvent,
                ServerPreConnectEventServerResult,
            },
            proxy::server::RegisteredServer,
        },
        dev::infrarust::proxy::{
            InfrarustChannelIdentifier, InfrarustPlayer, player::InfrarustPlayerSettings,
            server::InfrarustRegisteredServer,
        },
        net::kyori::adventure::text::Component,
    },
    handle::{ConfigServiceHandle, NewTypeHandle, PlayerRegistryHandle, PluginContextHandle},
    implementation::dev::infrarust::events::{
        ApplyEventResult, TryFromInfrarustEvent, TryFromInfrarustEventError,
    },
};

// PlayerChatEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ChatMessageEvent>
    for PlayerChatEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ChatMessageEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        let username = JString::from_str(env, &value.message)
            .map_err(TryFromInfrarustEventError::Java)?;

        let player = plugin_context
            .player_registry()
            .get_player_by_id(value.player_id())
            .ok_or(TryFromInfrarustEventError::MissingPlayer(value.player_id()))?;
        let player = player
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let pre_login_event = PlayerChatEvent::new(env, player, username)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(pre_login_event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::ChatMessageEvent>
    for PlayerChatEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::ChatMessageEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;

        let message = result.get_message(env)?;
        let message = Option::<JString>::try_from_jni(env, message)?;
        if let Some(message) = message {
            event.modify(message.try_to_string(env)?);
        }
        if !result.is_allowed(env)? {
            event.deny(infrarust_api::types::Component::default());
        }
        Ok(())
    }
}

// KickedFromServerEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::KickedFromServerEvent>
    for KickedFromServerEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::KickedFromServerEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();
        let player_registry =
            PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
        let config_service =
            ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));

        let player = plugin_context
            .player_registry()
            .get_player_by_id(value.player_id())
            .ok_or(TryFromInfrarustEventError::MissingPlayer(value.player_id()))?;
        let player = player
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let server_id = value
            .server
            .to_string()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let registered_server =
            InfrarustRegisteredServer::new(env, player_registry, config_service, server_id)
                .map_err(TryFromInfrarustEventError::Java)?;

        let reason = value
            .reason
            .clone()
            .unwrap_or_default()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        // Reflect the default result chosen by the proxy so Java listeners see the pending
        // action. KickedFromServerResult::SendToLimbo has no Velocity equivalent and falls
        // back to disconnecting the player.
        let result: KickedFromServerEventServerKickResult = match value.result() {
            infrarust_api::events::KickedFromServerResult::DisconnectPlayer { reason } => {
                let reason = reason
                    .clone()
                    .unwrap_or_else(|| value.reason.clone().unwrap_or_default());
                let reason = reason
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                KickedFromServerEventDisconnectPlayer::create(env, &reason)
                    .map_err(TryFromInfrarustEventError::Java)?
                    .into()
            }
            infrarust_api::events::KickedFromServerResult::Redirect(server) => {
                let player_registry =
                    PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
                let config_service =
                    ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));
                let server_id = server
                    .to_string()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                let registered_server = InfrarustRegisteredServer::new(
                    env,
                    player_registry,
                    config_service,
                    server_id,
                )
                .map_err(TryFromInfrarustEventError::Java)?;
                KickedFromServerEventRedirectPlayer::create(env, &registered_server)
                    .map_err(TryFromInfrarustEventError::Java)?
            }
            infrarust_api::events::KickedFromServerResult::Notify { message } => {
                let message = message
                    .clone()
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                KickedFromServerEventNotify::create(env, &message)
                    .map_err(TryFromInfrarustEventError::Java)?
                    .into()
            }
            _ => {
                let reason = value.reason.clone().unwrap_or_default();
                let reason = reason
                    .to_jni(env)
                    .map_err(TryFromInfrarustEventError::Java)?;
                KickedFromServerEventDisconnectPlayer::create(env, &reason)
                    .map_err(TryFromInfrarustEventError::Java)?
                    .into()
            }
        };

        let event = KickedFromServerEvent::new(
            env,
            &player,
            &registered_server,
            &reason,
            value.during_connect,
            &result,
        )
        .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::KickedFromServerEvent>
    for KickedFromServerEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::KickedFromServerEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;

        if env.is_instance_of(
            &result,
            &*KickedFromServerEventDisconnectPlayer::lookup_class(
                env,
                &jni::refs::LoaderContext::None,
            )?,
        )? {
            let result = KickedFromServerEventDisconnectPlayer::cast_local(env, result)?;
            let reason = result.get_reason_component(env)?;
            let reason = infrarust_api::types::Component::try_from_jni(env, reason)?;
            event.set_result(
                infrarust_api::events::KickedFromServerResult::DisconnectPlayer {
                    reason: Some(reason),
                },
            );
        } else if env.is_instance_of(
            &result,
            &*KickedFromServerEventRedirectPlayer::lookup_class(
                env,
                &jni::refs::LoaderContext::None,
            )?,
        )? {
            let result = KickedFromServerEventRedirectPlayer::cast_local(env, result)?;
            let server = result.get_server(env)?;
            let server = InfrarustRegisteredServer::cast_local(env, server)?;
            let server_id = server.server_id(env)?;
            let server_id = ServerId::new(server_id.try_to_string(env)?);
            event.set_result(infrarust_api::events::KickedFromServerResult::Redirect(
                server_id,
            ));
        } else if env.is_instance_of(
            &result,
            &*KickedFromServerEventNotify::lookup_class(env, &jni::refs::LoaderContext::None)?,
        )? {
            let result = KickedFromServerEventNotify::cast_local(env, result)?;
            let message = result.get_message_component(env)?;
            let message = infrarust_api::types::Component::try_from_jni(env, message)?;
            event.set_result(infrarust_api::events::KickedFromServerResult::Notify { message });
        }
        Ok(())
    }
}

// ServerPreConnectEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ServerPreConnectEvent>
    for ServerPreConnectEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ServerPreConnectEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        let player = value
            .player
            .clone()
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
        let original_server =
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

        let event = ServerPreConnectEvent::new3(env, player, original_server, previous_server)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::ServerPreConnectEvent>
    for ServerPreConnectEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::ServerPreConnectEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;

        if result.is_allowed(env)? {
            let server = result.get_server(env)?;
            let server = Option::<RegisteredServer>::try_from_jni(env, server)?;
            if let Some(server) = server {
                let server = InfrarustRegisteredServer::cast_local(env, server)?;
                let server_id = server.server_id(env)?;
                let server_id = ServerId::new(server_id.try_to_string(env)?);
                if server_id != event.server {
                    event.set_result(infrarust_api::events::ServerPreConnectResult::Redirect(
                        server_id,
                    ));
                }
            }
        } else {
            // Velocity's ServerResult.denied() carries no reason component.
            // ServerPreConnectResult::SendToLimbo has no Velocity equivalent and cannot
            // be expressed through ServerPreConnectEvent$ServerResult.
            event.set_result(infrarust_api::events::ServerPreConnectResult::Denied {
                reason: infrarust_api::types::Component::default(),
            });
        }
        Ok(())
    }
}

// PlayerChooseInitialServerEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PlayerChooseInitialServerEvent>
    for PlayerChooseInitialServerEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PlayerChooseInitialServerEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let player_registry =
            PlayerRegistryHandle::from_instance(Box::new(plugin_context.player_registry()));
        let config_service =
            ConfigServiceHandle::from_instance(Box::new(plugin_context.config_service()));
        let server_id = value
            .initial_server
            .to_string()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let initial_server =
            InfrarustRegisteredServer::new(env, player_registry, config_service, server_id)
                .map_err(TryFromInfrarustEventError::Java)?;

        let event = PlayerChooseInitialServerEvent::new(env, player, initial_server)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::PlayerChooseInitialServerEvent>
    for PlayerChooseInitialServerEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::PlayerChooseInitialServerEvent,
    ) -> jni::errors::Result<()> {
        let initial_server = self.get_initial_server(env)?;
        let initial_server = Option::<RegisteredServer>::try_from_jni(env, initial_server)?;

        match initial_server {
            Some(server) => {
                let server = InfrarustRegisteredServer::cast_local(env, server)?;
                let server_id = server.server_id(env)?;
                let server_id = ServerId::new(server_id.try_to_string(env)?);
                if server_id != event.initial_server {
                    event.set_result(
                        infrarust_api::events::PlayerChooseInitialServerResult::Redirect(server_id),
                    );
                }
            }
            // Velocity disconnects the player with its own "no available servers" message
            // when the initial server is empty, so a default reason Component is used.
            // PlayerChooseInitialServerResult::SendToLimbo has no Velocity equivalent and
            // cannot be expressed through PlayerChooseInitialServerEvent.
            None => {
                event.set_result(
                    infrarust_api::events::PlayerChooseInitialServerResult::Denied {
                        reason: infrarust_api::types::Component::default(),
                    },
                );
            }
        }
        Ok(())
    }
}

// ServerPostConnectEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::ServerPostConnectEvent>
    for ServerPostConnectEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::ServerPostConnectEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let plugin_context = plugin_context_handle.into_instance();

        let player = value
            .player
            .clone()
            .to_jni(env)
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

        let event = ServerPostConnectEvent::new(env, player, previous_server)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

// PlayerClientBrandEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PlayerClientBrandEvent>
    for PlayerClientBrandEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PlayerClientBrandEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let brand = value
            .brand
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let event = PlayerClientBrandEvent::new(env, player, brand)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

// PlayerResourcePackStatusEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PlayerResourcePackStatusEvent>
    for PlayerResourcePackStatusEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PlayerResourcePackStatusEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let pack_id = match &value.pack_id {
            Some(pack_id) => (*pack_id)
                .to_jni(env)
                .map_err(TryFromInfrarustEventError::Java)?,
            None => UUID::null(),
        };

        let status = match value.status {
            infrarust_api::player::ResourcePackStatus::SuccessfullyLoaded => {
                PlayerResourcePackStatusEventStatus::SUCCESSFUL(env)
            }
            infrarust_api::player::ResourcePackStatus::Declined => {
                PlayerResourcePackStatusEventStatus::DECLINED(env)
            }
            infrarust_api::player::ResourcePackStatus::FailedDownload => {
                PlayerResourcePackStatusEventStatus::FAILED_DOWNLOAD(env)
            }
            infrarust_api::player::ResourcePackStatus::Accepted => {
                PlayerResourcePackStatusEventStatus::ACCEPTED(env)
            }
            infrarust_api::player::ResourcePackStatus::Downloaded => {
                PlayerResourcePackStatusEventStatus::DOWNLOADED(env)
            }
            infrarust_api::player::ResourcePackStatus::InvalidUrl => {
                PlayerResourcePackStatusEventStatus::INVALID_URL(env)
            }
            infrarust_api::player::ResourcePackStatus::FailedReload => {
                PlayerResourcePackStatusEventStatus::FAILED_RELOAD(env)
            }
            infrarust_api::player::ResourcePackStatus::Discarded => {
                PlayerResourcePackStatusEventStatus::DISCARDED(env)
            }
            // Velocity's Status enum has no "unknown" variant, so unrecognized protocol
            // status ids are reported as DISCARDED (a terminal, neutral status).
            _ => PlayerResourcePackStatusEventStatus::DISCARDED(env),
        }
        .map_err(TryFromInfrarustEventError::Java)?;

        // The origin (ResourcePackOrigin: Proxy/Backend) has no equivalent on Velocity's
        // PlayerResourcePackStatusEvent and is dropped.
        let event = PlayerResourcePackStatusEvent::new4(
            env,
            player,
            pack_id,
            status,
            ::jni::objects::JObject::null(),
        )
        .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

// PlayerSettingsChangedEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PlayerSettingsChangedEvent>
    for PlayerSettingsChangedEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PlayerSettingsChangedEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let locale = value
            .settings
            .locale
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let chat_mode = format!("{:?}", value.settings.chat_mode)
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let main_hand = format!("{:?}", value.settings.main_hand)
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;
        let particle_status = format!("{:?}", value.settings.particle_status)
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        let settings = InfrarustPlayerSettings::new(
            env,
            locale,
            value.settings.view_distance as i8,
            chat_mode,
            value.settings.chat_colors,
            value.settings.skin_parts.bits() as i8,
            main_hand,
            value.settings.text_filtering,
            value.settings.allow_listing,
            particle_status,
        )
        .map_err(TryFromInfrarustEventError::Java)?;

        let event = PlayerSettingsChangedEvent::new(env, player, settings)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}

// PlayerChannelRegisterEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::PlayerChannelRegisterEvent>
    for PlayerChannelRegisterEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::PlayerChannelRegisterEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(TryFromInfrarustEventError::Java)?;

        // Velocity's event has no direction, so the infrarust PacketDirection is dropped.
        let channels = ArrayList::new(env).map_err(TryFromInfrarustEventError::Java)?;
        for channel in &value.channels {
            let channel = channel
                .clone()
                .to_jni(env)
                .map_err(TryFromInfrarustEventError::Java)?;
            let channel = InfrarustChannelIdentifier::new(env, channel)
                .map_err(TryFromInfrarustEventError::Java)?;
            channels
                .add(env, channel)
                .map_err(TryFromInfrarustEventError::Java)?;
        }
        let channels = JList::cast_local(env, channels)
            .map_err(TryFromInfrarustEventError::Java)?;

        let event = PlayerChannelRegisterEvent::new(env, player, channels)
            .map_err(TryFromInfrarustEventError::Java)?;
        Ok(event)
    }
}
