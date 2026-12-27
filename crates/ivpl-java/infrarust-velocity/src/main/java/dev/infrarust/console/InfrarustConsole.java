package dev.infrarust.console;

import com.velocitypowered.api.permission.Tristate;
import com.velocitypowered.api.proxy.ConsoleCommandSource;

public class InfrarustConsole implements ConsoleCommandSource {

    @Override
    public Tristate getPermissionValue(String permission) {
        return Tristate.TRUE;
    }

}
