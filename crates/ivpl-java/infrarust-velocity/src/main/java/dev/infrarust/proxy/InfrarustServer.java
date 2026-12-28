package dev.infrarust.proxy;

import java.net.InetSocketAddress;
import java.util.Collection;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import com.velocitypowered.api.command.CommandManager;
import com.velocitypowered.api.event.EventManager;
import com.velocitypowered.api.plugin.PluginManager;
import com.velocitypowered.api.proxy.ConsoleCommandSource;
import com.velocitypowered.api.proxy.Player;
import com.velocitypowered.api.proxy.ProxyServer;
import com.velocitypowered.api.proxy.config.ProxyConfig;
import com.velocitypowered.api.proxy.messages.ChannelRegistrar;
import com.velocitypowered.api.proxy.player.ResourcePackInfo;
import com.velocitypowered.api.proxy.server.RegisteredServer;
import com.velocitypowered.api.proxy.server.ServerInfo;
import com.velocitypowered.api.scheduler.Scheduler;
import com.velocitypowered.api.util.ProxyVersion;
import dev.infrarust.NativeFinalize;
import dev.infrarust.command.InfrarustCommandManager;
import dev.infrarust.event.InfrarustEventManager;
import dev.infrarust.plugin.InfrarustPluginManager;
import dev.infrarust.proxy.server.InfrarustRegisteredServer;
import dev.infrarust.scheduler.InfrarustScheduler;
import io.github.jni_rs.jbindgen.RustPrimitive;
import net.kyori.adventure.text.Component;

public class InfrarustServer extends NativeFinalize implements ProxyServer {

    @RustPrimitive("crate::java::handle::PluginContextHandle")
    protected final long plugin_context_handle;
    @RustPrimitive("crate::java::handle::RuntimeHandle")
    protected final long runtime_handle;
    protected final InfrarustEventManager eventManager;
    protected final InfrarustScheduler scheduler;
    protected final InfrarustPluginManager pluginManager;
    protected final InfrarustCommandManager commandManager;

    public InfrarustServer(
            @RustPrimitive("crate::java::handle::PluginContextHandle") long plugin_context_handle,
            @RustPrimitive("crate::java::handle::RuntimeHandle") long runtime_handle) {
        super(()->native_finalize(plugin_context_handle, runtime_handle));
        this.plugin_context_handle = plugin_context_handle;
        this.runtime_handle = runtime_handle;
        this.pluginManager = new InfrarustPluginManager(this);

        this.eventManager = native_get_event_manager(plugin_context_handle, this.pluginManager);
        this.scheduler = native_get_scheduler(plugin_context_handle, this);
        this.commandManager = native_get_command_manager(plugin_context_handle, this);
    }

    public static native void native_finalize(
            @RustPrimitive("crate::java::handle::PluginContextHandle") long plugin_context_handle,
            @RustPrimitive("crate::java::handle::RuntimeHandle") long runtime_handle);

    public static native InfrarustEventManager native_get_event_manager(
            @RustPrimitive("crate::java::handle::PluginContextHandle") long plugin_context_handle,
            InfrarustPluginManager pluginManager);

    public static native InfrarustScheduler native_get_scheduler(
            @RustPrimitive("crate::java::handle::PluginContextHandle") long plugin_context_handle,
            InfrarustServer server);

    public static native InfrarustCommandManager native_get_command_manager(
            @RustPrimitive("crate::java::handle::PluginContextHandle") long plugin_context_handle,
            InfrarustServer server);

    public native Optional<Player> native_get_player_by_uuid(long uuid_1, long uuid_2);

    public native Optional<Player> native_get_player_by_name(String name);

    public native InfrarustPlayer[] native_get_all_players();

    public native InfrarustPlayer[] native_match_player(String name);

    public native int native_get_player_count();

    public native Optional<RegisteredServer> native_get_server(String server_name);

    public native InfrarustRegisteredServer[] native_get_all_servers();

    public native InfrarustRegisteredServer[] native_match_server(String name);

    private native InetSocketAddress native_get_bound_address();

    public native void native_shutdown(Component component);
    public native boolean native_is_shutting_down();


    @Override
    public void shutdown(Component component) {
        this.native_shutdown(component);
    }

    @Override
    public void shutdown() {
        this.native_shutdown(null);
    }

    @Override
    public boolean isShuttingDown() {
        return this.native_is_shutting_down();
    }

    @Override
    public void closeListeners() {

    }

    @Override
    public Optional<Player> getPlayer(String name) {
        return this.native_get_player_by_name(name);
    }

    @Override
    public Optional<Player> getPlayer(UUID uuid) {
        return this.native_get_player_by_uuid(uuid.getMostSignificantBits(),
                uuid.getLeastSignificantBits());
    }

    @Override
    public Collection<Player> getAllPlayers() {
        return List.of(this.native_get_all_players());
    }

    @Override
    public Collection<Player> matchPlayer(String s) {
        return List.of(this.native_match_player(s));
    }

    @Override
    public int getPlayerCount() {
        return this.native_get_player_count();
    }

    @Override
    public Optional<RegisteredServer> getServer(String s) {
        return this.native_get_server(s);
    }

    @Override
    public Collection<RegisteredServer> getAllServers() {
        return List.of(this.native_get_all_servers());
    }

    @Override
    public Collection<RegisteredServer> matchServer(String s) {
        return List.of(this.native_match_server(s));
    }

    @Override
    public RegisteredServer createRawRegisteredServer(ServerInfo serverInfo) {
        return null;
    }

    @Override
    public RegisteredServer registerServer(ServerInfo serverInfo) {
        return null;
    }

    @Override
    public void unregisterServer(ServerInfo serverInfo) {

    }

    @Override
    public ConsoleCommandSource getConsoleCommandSource() {
        return null;
    }

    @Override
    public PluginManager getPluginManager() {
        return this.pluginManager;
    }

    @Override
    public EventManager getEventManager() {
        return this.eventManager;
    }

    @Override
    public CommandManager getCommandManager() {
        return this.commandManager;
    }

    @Override
    public Scheduler getScheduler() {
        return this.scheduler;
    }

    @Override
    public ChannelRegistrar getChannelRegistrar() {
        return null;
    }

    @Override
    public InetSocketAddress getBoundAddress() {
        return this.native_get_bound_address();
    }

    @Override
    public ProxyConfig getConfiguration() {
        return null;
    }

    @Override
    public ProxyVersion getVersion() {
        return new ProxyVersion("Infrarust", "Infrarust", "<unknown>");
    }

    @Override
    public ResourcePackInfo.Builder createResourcePackBuilder(String s) {
        return null;
    }
}
