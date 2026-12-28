package dev.infrarust.proxy.server;

import com.velocitypowered.api.proxy.Player;
import com.velocitypowered.api.proxy.ServerConnection;
import com.velocitypowered.api.proxy.messages.ChannelIdentifier;
import com.velocitypowered.api.proxy.messages.PluginMessageEncoder;
import com.velocitypowered.api.proxy.server.RegisteredServer;
import com.velocitypowered.api.proxy.server.ServerInfo;
import org.checkerframework.checker.nullness.qual.Nullable;

import java.util.Optional;

public class InfrarustServerConnection implements ServerConnection {

    private final RegisteredServer server;
    @Nullable
    private final Player player;

    public InfrarustServerConnection(RegisteredServer server, @Nullable Player player) {
        this.server = server;
        this.player = player;
    }

    @Override
    public RegisteredServer getServer() {
        return this.server;
    }

    @Override
    public Optional<RegisteredServer> getPreviousServer() {
        return Optional.empty();
    }

    @Override
    public ServerInfo getServerInfo() {
        return this.server.getServerInfo();
    }

    @Nullable
    @Override
    public Player getPlayer() {
        return this.player;
    }

    @Override
    public boolean isClientLoaded() {
        return false;
    }

    @Override
    public boolean sendPluginMessage(ChannelIdentifier identifier, byte[] data) {
        return false;
    }

    @Override
    public boolean sendPluginMessage(ChannelIdentifier identifier, PluginMessageEncoder dataEncoder) {
        return false;
    }
}
