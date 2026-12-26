package dev.infrarust.proxy.player;

import com.velocitypowered.api.proxy.player.PlayerSettings;
import com.velocitypowered.api.proxy.player.SkinParts;

import java.util.Locale;

public class InfrarustPlayerSettings implements PlayerSettings {

    private final String locale;
    private final byte viewDistance;
    private final String chatMode;
    private final boolean chatColors;
    private final byte skinParts;
    private final String mainHand;
    private final boolean textFiltering;
    private final boolean allowListing;
    private final String particleStatus;

    public InfrarustPlayerSettings(String locale, byte viewDistance, String chatMode,
            boolean chatColors, byte skinParts, String mainHand, boolean textFiltering,
            boolean allowListing, String particleStatus) {
        this.locale = locale;
        this.viewDistance = viewDistance;
        this.chatMode = chatMode;
        this.chatColors = chatColors;
        this.skinParts = skinParts;
        this.mainHand = mainHand;
        this.textFiltering = textFiltering;
        this.allowListing = allowListing;
        this.particleStatus = particleStatus;
    }

    @Override
    public Locale getLocale() {
        return Locale.forLanguageTag(this.locale);
    }

    @Override
    public byte getViewDistance() {
        return this.viewDistance;
    }

    @Override
    public ChatMode getChatMode() {
        return switch (this.chatMode) {
            case "Enabled" -> ChatMode.SHOWN;
            case "CommandsOnly" -> ChatMode.COMMANDS_ONLY;
            case "Hidden" -> ChatMode.HIDDEN;
            default -> ChatMode.SHOWN;
        };
    }

    @Override
    public boolean hasChatColors() {
        return this.chatColors;
    }

    @Override
    public SkinParts getSkinParts() {
        return new SkinParts(this.skinParts);
    }

    @Override
    public MainHand getMainHand() {
        return switch (this.mainHand) {
            case "Left" -> MainHand.LEFT;
            case "Right" -> MainHand.RIGHT;
            default -> MainHand.RIGHT;
        };
    }

    @Override
    public boolean isClientListingAllowed() {
        return this.allowListing;
    }

    @Override
    public boolean isTextFilteringEnabled() {
        return this.textFiltering;
    }

    @Override
    public ParticleStatus getParticleStatus() {
        return switch (this.particleStatus) {
            case "All" -> ParticleStatus.ALL;
            case "Decreased" -> ParticleStatus.DECREASED;
            case "Minimal" -> ParticleStatus.MINIMAL;
            default -> ParticleStatus.ALL;
        };
    }
}
