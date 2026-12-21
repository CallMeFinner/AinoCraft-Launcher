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

public class GLFWJoystickCallback implements GLFWJoystickCallbackI {
    private final GLFWJoystickCallbackI delegate;
    protected GLFWJoystickCallback(GLFWJoystickCallbackI delegate) { this.delegate = delegate; }
    public static GLFWJoystickCallback create(GLFWJoystickCallbackI delegate) {
        return delegate == null ? null : new GLFWJoystickCallback(delegate);
    }
    public static GLFWJoystickCallback create(long address) { return null; }
    @Override public void invoke(int jid, int event) {
        if (delegate != null) delegate.invoke(jid, event);
    }
    public long address() { return 1L; }
    public void free() { }
}
