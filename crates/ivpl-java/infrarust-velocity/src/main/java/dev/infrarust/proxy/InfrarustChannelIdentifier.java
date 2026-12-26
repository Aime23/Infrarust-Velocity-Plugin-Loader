package dev.infrarust.proxy;

import com.velocitypowered.api.proxy.messages.ChannelIdentifier;

public class InfrarustChannelIdentifier implements ChannelIdentifier {

    private final String id;

    public InfrarustChannelIdentifier(String id) {
        this.id = id;
    }

    @Override
    public String getId() {
        return this.id;
    }
}
