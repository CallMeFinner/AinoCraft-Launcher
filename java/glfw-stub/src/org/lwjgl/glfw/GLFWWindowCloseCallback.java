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

public class GLFWWindowCloseCallback implements GLFWWindowCloseCallbackI {
    private final GLFWWindowCloseCallbackI delegate;
    protected GLFWWindowCloseCallback(GLFWWindowCloseCallbackI delegate) { this.delegate = delegate; }
    public static GLFWWindowCloseCallback create(GLFWWindowCloseCallbackI delegate) {
        return delegate == null ? null : new GLFWWindowCloseCallback(delegate);
    }
    public static GLFWWindowCloseCallback create(long address) { return null; }
    @Override public void invoke(long window) {
        if (delegate != null) delegate.invoke(window);
    }
    public long address() { return 1L; }
    public void free() { }
}
