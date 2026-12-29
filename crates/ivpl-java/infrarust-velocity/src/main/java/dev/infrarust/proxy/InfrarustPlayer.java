package dev.infrarust.proxy;

import com.velocitypowered.api.network.HandshakeIntent;
import com.velocitypowered.api.network.ProtocolState;
import com.velocitypowered.api.network.ProtocolVersion;
import com.velocitypowered.api.permission.Tristate;
import com.velocitypowered.api.proxy.ConnectionRequestBuilder;
import com.velocitypowered.api.proxy.Player;
import com.velocitypowered.api.proxy.ServerConnection;
import com.velocitypowered.api.proxy.crypto.IdentifiedKey;
import com.velocitypowered.api.proxy.messages.ChannelIdentifier;
import com.velocitypowered.api.proxy.messages.PluginMessageEncoder;
import com.velocitypowered.api.proxy.player.PlayerSettings;
import com.velocitypowered.api.proxy.player.ResourcePackInfo;
import com.velocitypowered.api.proxy.player.TabList;
import com.velocitypowered.api.proxy.server.RegisteredServer;
import com.velocitypowered.api.util.GameProfile;
import com.velocitypowered.api.util.ModInfo;
import com.velocitypowered.api.util.ServerLink;
import dev.infrarust.NativeFinalize;
import io.github.jni_rs.jbindgen.RustPrimitive;
import java.net.InetSocketAddress;
import java.util.Collection;
import java.util.List;
import java.util.Locale;
import java.util.Optional;
import java.util.UUID;
import net.kyori.adventure.chat.ChatType;
import net.kyori.adventure.identity.Identity;
import net.kyori.adventure.key.Key;
import net.kyori.adventure.text.Component;
import org.checkerframework.checker.nullness.qual.Nullable;
import org.jetbrains.annotations.NotNull;

public class InfrarustPlayer extends NativeFinalize implements Player {
  @RustPrimitive("crate::java::handle::PlayerHandle")
  protected final long player_handle;

  @RustPrimitive("crate::java::handle::RuntimeHandle")
  protected final long tokio_handle;

  public InfrarustPlayer(
      @RustPrimitive("crate::java::handle::PlayerHandle") long playerHandle,
      @RustPrimitive("crate::java::handle::RuntimeHandle") long tokioHandle) {
    super(() -> native_finalize(playerHandle, tokioHandle));
    player_handle = playerHandle;
    tokio_handle = tokioHandle;
  }

  public static native void native_finalize(
      @RustPrimitive("crate::java::handle::PlayerHandle") long playerHandle,
      @RustPrimitive("crate::java::handle::RuntimeHandle") long tokioHandle);

  private native String native_get_username();

  private native UUID native_get_unique_id();
  private native UUID native_get_session_id();

  private native Optional<ServerConnection> native_get_current_server();

  private native void native_disconnect(Component component);

  @Override
  public String getUsername() {
    return this.native_get_username();
  }

  @Override
  public @Nullable Locale getEffectiveLocale() {
    return null;
  }

  @Override
  public void setEffectiveLocale(Locale locale) {}

  @Override
  public UUID getUniqueId() {
    return this.native_get_unique_id();
  }

  @Override
  public UUID getSessionId() {
    return this.native_get_session_id();
  }

  @Override
  public Optional<ServerConnection> getCurrentServer() {
    return this.native_get_current_server();
  }

  @Override
  public PlayerSettings getPlayerSettings() {
    return null;
  }

  @Override
  public boolean hasSentPlayerSettings() {
    return false;
  }

  @Override
  public Optional<ModInfo> getModInfo() {
    return Optional.empty();
  }

  @Override
  public long getPing() {
    return 0;
  }

  @Override
  public boolean isOnlineMode() {
    return false;
  }

  @Override
  public ConnectionRequestBuilder createConnectionRequest(RegisteredServer server) {
    return null;
  }

  @Override
  public List<GameProfile.Property> getGameProfileProperties() {
    return List.of();
  }

  @Override
  public void setGameProfileProperties(List<GameProfile.Property> properties) {}

  @Override
  public GameProfile getGameProfile() {
    return null;
  }

  @Override
  public void clearPlayerListHeaderAndFooter() {}

  @Override
  public Component getPlayerListHeader() {
    return null;
  }

  @Override
  public Component getPlayerListFooter() {
    return null;
  }

  @Override
  public TabList getTabList() {
    return null;
  }

  @Override
  public void disconnect(Component reason) {
    this.native_disconnect(reason);
  }

  @Override
  public void spoofChatInput(String input) {}

  @Override
  public void sendResourcePack(String url) {}

  @Override
  public void sendResourcePack(String url, byte[] hash) {}

  @Override
  public void sendResourcePackOffer(ResourcePackInfo packInfo) {}

  @Override
  public @Nullable ResourcePackInfo getAppliedResourcePack() {
    return null;
  }

  @Override
  public @Nullable ResourcePackInfo getPendingResourcePack() {
    return null;
  }

  @Override
  public @NotNull Collection<ResourcePackInfo> getAppliedResourcePacks() {
    return List.of();
  }

  @Override
  public @NotNull Collection<ResourcePackInfo> getPendingResourcePacks() {
    return List.of();
  }

  @Override
  public boolean sendPluginMessage(@NotNull ChannelIdentifier identifier, byte @NotNull [] data) {
    return false;
  }

  @Override
  public boolean sendPluginMessage(
      @NotNull ChannelIdentifier identifier, @NotNull PluginMessageEncoder dataEncoder) {
    return false;
  }

  @Override
  public @Nullable String getClientBrand() {
    return "";
  }

  @Override
  public void addCustomChatCompletions(@NotNull Collection<String> completions) {}

  @Override
  public void removeCustomChatCompletions(@NotNull Collection<String> completions) {}

  @Override
  public void setCustomChatCompletions(@NotNull Collection<String> completions) {}

  @Override
  public void transferToHost(@NotNull InetSocketAddress address) {}

  @Override
  public void storeCookie(Key key, byte[] data) {}

  @Override
  public void requestCookie(Key key) {}

  @Override
  public void setServerLinks(@NotNull List<ServerLink> links) {}

  public native boolean native_get_permission_value(String permission);

  @Override
  public Tristate getPermissionValue(String permission) {
    return Tristate.fromBoolean(this.native_get_permission_value(permission));
  }

  public native InetSocketAddress native_get_remote_address();

  @Override
  public InetSocketAddress getRemoteAddress() {
    return null;
  }

  @Nullable
  public native InetSocketAddress native_get_virtual_host();

  @Override
  public Optional<InetSocketAddress> getVirtualHost() {
    return Optional.ofNullable(this.native_get_virtual_host());
  }

  @Nullable
  public native String native_get_raw_virtual_host();

  @Override
  public Optional<String> getRawVirtualHost() {
    return Optional.ofNullable(this.native_get_raw_virtual_host());
  }

  public native boolean native_is_active();

  @Override
  public boolean isActive() {
    return this.native_is_active();
  }

  public native ProtocolVersion native_get_protocol_version();

  @Override
  public ProtocolVersion getProtocolVersion() {
    return this.native_get_protocol_version();
  }

  @Override
  public ProtocolState getProtocolState() {
    return null;
  }

  @Override
  public HandshakeIntent getHandshakeIntent() {
    return null;
  }

  @Override
  public @Nullable IdentifiedKey getIdentifiedKey() {
    return null;
  }

  @Override
  public @NotNull Identity identity() {
    return Identity.identity(this.getUniqueId());
  }

  private native void native_send_message(final @NotNull Component message);

  @Override
  public void sendMessage(final @NotNull Component message) {
    this.native_send_message(message);
  }

  @Override
  public void sendMessage(final @NotNull Component message, final @NotNull ChatType.Bound type) {
    this.native_send_message(message);
  }
}
