/*
 * AinoCraft bridge between the Android surface/touch layer and
 * the pure-Java GLFW stub. The Rust app owns the surface and EGL
 * context; it feeds input events in here and is notified on
 * buffer swap. Written for AinoCraft-Launcher.
 */
package com.ainsoft.ainocraft.glfw;

import java.util.ArrayDeque;
import java.util.Queue;

public final class Bridge {
    private static final Queue<Runnable> EVENTS = new ArrayDeque<Runnable>();

    public static volatile int windowWidth =
        Integer.getInteger("ainocraft.windowWidth", 1280);
    public static volatile int windowHeight =
        Integer.getInteger("ainocraft.windowHeight", 720);
    public static volatile boolean shouldClose = false;
    public static volatile double cursorX = 0;
    public static volatile double cursorY = 0;
    public static volatile String clipboard = "";
    public static volatile long frameCount = 0;

    static {
        String lib = System.getProperty("ainocraft.bridgeLib");
        if (lib != null && !lib.isEmpty()) {
            try {
                System.load(lib);
            } catch (Throwable ignored) {
                // Swap stays a counted no-op until the bridge
                // library is present; launch code reports it.
            }
        }
    }

    private Bridge() {
    }

    public static synchronized void post(Runnable event) {
        EVENTS.add(event);
    }

    /** Called by glfwPollEvents on the game thread. */
    public static void drainEvents() {
        for (;;) {
            Runnable event;
            synchronized (Bridge.class) {
                event = EVENTS.poll();
            }
            if (event == null) {
                return;
            }
            event.run();
        }
    }

    /**
     * Native swap hook implemented by the AinoCraft bridge
     * library when present (EGL swap on the Android surface).
     * Absent during desktop tests, where swap is a no-op count.
     */
    public static native void nativeSwapBuffers();

    private static boolean nativeSwapAvailable = true;

    public static void swapBuffers() {
        frameCount++;
        if (!nativeSwapAvailable) {
            return;
        }
        try {
            nativeSwapBuffers();
        } catch (UnsatisfiedLinkError e) {
            nativeSwapAvailable = false;
        }
    }
}
