package dev.infrarust.proxy.server;

import java.util.Collection;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import org.jetbrains.annotations.NotNull;
import com.velocitypowered.api.proxy.Player;
import com.velocitypowered.api.proxy.messages.ChannelIdentifier;
import com.velocitypowered.api.proxy.messages.PluginMessageEncoder;
import com.velocitypowered.api.proxy.server.PingOptions;
import com.velocitypowered.api.proxy.server.RegisteredServer;
import com.velocitypowered.api.proxy.server.ServerInfo;
import com.velocitypowered.api.proxy.server.ServerPing;
import dev.infrarust.NativeFinalize;
import dev.infrarust.proxy.InfrarustPlayer;
import io.github.jni_rs.jbindgen.RustPrimitive;

public class InfrarustRegisteredServer extends NativeFinalize implements RegisteredServer {

    @RustPrimitive("crate::java::handle::PlayerRegistryHandle")
    protected final long player_registry_handle;

    @RustPrimitive("crate::java::handle::ConfigServiceHandle")
    protected final long config_service_handle;

    protected final String server_id;

    public InfrarustRegisteredServer(
            @RustPrimitive("crate::java::handle::PlayerRegistryHandle") long playerRegistryHandle,
            @RustPrimitive("crate::java::handle::ConfigServiceHandle") long configServiceHandle,
            String serverId) {
        super(() -> native_finalize(playerRegistryHandle, configServiceHandle));
        player_registry_handle = playerRegistryHandle;
        config_service_handle = configServiceHandle;
        server_id = serverId;
    }

    public static native void native_finalize(
            @RustPrimitive("crate::java::handle::PlayerRegistryHandle") long playerRegistryHandle,
            @RustPrimitive("crate::java::handle::ConfigServiceHandle") long configServiceHandle);

    private native ServerInfo native_get_server_info();

    private native InfrarustPlayer[] native_get_players_connected();

    private native CompletableFuture<ServerPing> native_ping(PingOptions pingOptions);

    @Override
    public ServerInfo getServerInfo() {
        return this.native_get_server_info();
    }

    @Override
    public Collection<Player> getPlayersConnected() {
        return List.of(this.native_get_players_connected());
    }

    @Override
    public CompletableFuture<ServerPing> ping() {
        return this.native_ping(null);
    }

    @Override
    public CompletableFuture<ServerPing> ping(PingOptions pingOptions) {
        return this.native_ping(pingOptions);
    }

    @Override
    public boolean sendPluginMessage(@NotNull ChannelIdentifier identifier, byte @NotNull [] data) {
        return false;
    }

    @Override
    public boolean sendPluginMessage(@NotNull ChannelIdentifier identifier,
            @NotNull PluginMessageEncoder dataEncoder) {
        return false;
    }
}
