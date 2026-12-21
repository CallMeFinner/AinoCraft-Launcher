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

public class GLFWScrollCallback implements GLFWScrollCallbackI {
    private final GLFWScrollCallbackI delegate;
    protected GLFWScrollCallback(GLFWScrollCallbackI delegate) { this.delegate = delegate; }
    public static GLFWScrollCallback create(GLFWScrollCallbackI delegate) {
        return delegate == null ? null : new GLFWScrollCallback(delegate);
    }
    public static GLFWScrollCallback create(long address) { return null; }
    @Override public void invoke(long window, double xoffset, double yoffset) {
        if (delegate != null) delegate.invoke(window, xoffset, yoffset);
    }
    public long address() { return 1L; }
    public void free() { }
}
