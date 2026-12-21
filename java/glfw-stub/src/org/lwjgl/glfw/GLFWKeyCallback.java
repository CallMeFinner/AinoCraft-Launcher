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

public class GLFWKeyCallback implements GLFWKeyCallbackI {
    private final GLFWKeyCallbackI delegate;
    protected GLFWKeyCallback(GLFWKeyCallbackI delegate) { this.delegate = delegate; }
    public static GLFWKeyCallback create(GLFWKeyCallbackI delegate) {
        return delegate == null ? null : new GLFWKeyCallback(delegate);
    }
    public static GLFWKeyCallback create(long address) { return null; }
    @Override public void invoke(long window, int key, int scancode, int action, int mods) {
        if (delegate != null) delegate.invoke(window, key, scancode, action, mods);
    }
    public long address() { return 1L; }
    public void free() { }
}
