package dev.infrarust;

import java.lang.ref.Cleaner;

public abstract class NativeFinalize implements AutoCloseable {
    private static final Cleaner cleaner = Cleaner.create();
    private final Cleaner.Cleanable cleanable;

    protected NativeFinalize(Runnable cleanup) {
        cleanable = cleaner.register(this, cleanup);
    }

    public void close() {
        cleanable.clean();
    }

}
