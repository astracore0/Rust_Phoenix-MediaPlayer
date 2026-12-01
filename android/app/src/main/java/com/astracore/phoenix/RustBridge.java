package com.astracore.phoenix;

public class RustBridge {
    static {
        System.loadLibrary("phoenix_core");
    }

    public static native String scanFolders(String rootsPipeSeparated, String dbPath);
    public static native void recordProgress(String dbPath, String videoPath, long posMs, long durMs, long nowUnix);
}
