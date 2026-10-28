use infrarust_api::event::ResultedEvent;
use jni::objects::JString;

use crate::java::{
    ToJni, TryFromJni,
    generated::com::velocitypowered::api::{
        command::CommandSource,
        event::command::{
            CommandExecuteEvent, CommandExecuteEventInvocationInfo, CommandExecuteEventSignedState,
            CommandExecuteEventSource,
        },
    },
    handle::PluginContextHandle,
    implementation::dev::infrarust::events::{
        ApplyEventResult, TryFromInfrarustEvent, TryFromInfrarustEventError,
    },
};

// CommandExecuteEvent

impl<'local> TryFromInfrarustEvent<'local, infrarust_api::events::CommandExecuteEvent>
    for CommandExecuteEvent<'local>
{
    fn try_from_infrarust_event(
        value: &infrarust_api::events::CommandExecuteEvent,
        env: &mut ::jni::Env<'local>,
        plugin_context_handle: PluginContextHandle,
    ) -> Result<Self, TryFromInfrarustEventError> {
        let player = value
            .player
            .clone()
            .to_jni(env)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        let command_source = CommandSource::cast_local(env, player)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        // The command is stored without the leading slash, matching Velocity's "command
        // without first slash". The server (Option<ServerId>) has no equivalent on
        // Velocity's CommandExecuteEvent and is dropped.
        let command = value
            .command
            .clone()
            .to_jni(env)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        // Infrarust only exposes a signed bool, so SIGNED_WITHOUT_ARGS and UNSUPPORTED are
        // not distinguishable; signed commands are reported as SIGNED_WITH_ARGS and
        // unsigned ones as UNSIGNED.
        let signed_state = if value.signed {
            CommandExecuteEventSignedState::SIGNED_WITH_ARGS(env)
        } else {
            CommandExecuteEventSignedState::UNSIGNED(env)
        }
        .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        // The invocation source is always a player here.
        let source = CommandExecuteEventSource::PLAYER(env)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        let invocation_info = CommandExecuteEventInvocationInfo::new(env, signed_state, source)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;

        let event = CommandExecuteEvent::new3(env, command_source, command, invocation_info)
            .map_err(|err| TryFromInfrarustEventError::Java(err))?;
        return Ok(event);
    }
}

impl<'local> ApplyEventResult<'local, infrarust_api::events::CommandExecuteEvent>
    for CommandExecuteEvent<'local>
{
    fn apply_event_result(
        &self,
        env: &mut ::jni::Env<'local>,
        event: &mut infrarust_api::events::CommandExecuteEvent,
    ) -> jni::errors::Result<()> {
        let result = self.get_result_1(env)?;
        if result.is_forward_to_server(env)? {
            // Velocity's forwardToServer(newCommand) carries a rewritten command that
            // CommandExecuteResult::ForwardToBackend cannot express; the rewrite is dropped.
            event.set_result(infrarust_api::events::CommandExecuteResult::ForwardToBackend);
            return Ok(());
        }
        let command = result.get_command(env)?;
        let command = Option::<JString>::try_from_jni(env, command)?;
        if let Some(command) = command {
            // Velocity's CommandResult.command(newCommand) is an allowed command with a
            // rewritten command.
            let command = command.try_to_string(env)?;
            event.set_result(infrarust_api::events::CommandExecuteResult::Modify { command });
            return Ok(());
        }
        if result.is_allowed(env)? {
            // Allow is the default result.
            return Ok(());
        }
        // Velocity's CommandResult.denied() carries no reason.
        event.set_result(infrarust_api::events::CommandExecuteResult::Deny { reason: None });
        return Ok(());
    }
}
