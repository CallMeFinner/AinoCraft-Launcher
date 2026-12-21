/*
 * AinoCraft GLFW stub. Original implementation written for
 * AinoCraft-Launcher: a pure-Java window/input layer with the
 * LWJGL GLFW API surface Minecraft calls. API names and constant
 * values follow the GLFW specification as exposed by LWJGL
 * (BSD 3-Clause, see NOTICE.md). No native libglfw is loaded;
 * the Android surface and EGL context are owned by the
 * AinoCraft bridge, input arrives from touch controls.
 */
package org.lwjgl.glfw;

public class GLFWMonitorCallback implements GLFWMonitorCallbackI {
    private final GLFWMonitorCallbackI delegate;
    protected GLFWMonitorCallback(GLFWMonitorCallbackI delegate) { this.delegate = delegate; }
    public static GLFWMonitorCallback create(GLFWMonitorCallbackI delegate) {
        return delegate == null ? null : new GLFWMonitorCallback(delegate);
    }
    public static GLFWMonitorCallback create(long address) { return null; }
    @Override public void invoke(long monitor, int event) {
        if (delegate != null) delegate.invoke(monitor, event);
    }
    public long address() { return 1L; }
    public void free() { }
}
