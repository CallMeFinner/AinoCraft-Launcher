/* AinoCraft GLFW stub: see GLFW.java header. */
package org.lwjgl.glfw;

import java.io.PrintStream;

public class GLFWErrorCallback implements GLFWErrorCallbackI {
    private final GLFWErrorCallbackI delegate;

    protected GLFWErrorCallback(GLFWErrorCallbackI delegate) {
        this.delegate = delegate;
    }

    public static GLFWErrorCallback create(GLFWErrorCallbackI delegate) {
        return delegate == null ? null : new GLFWErrorCallback(delegate);
    }

    public static GLFWErrorCallback createPrint() {
        return createPrint(System.err);
    }

    public static GLFWErrorCallback createPrint(final PrintStream stream) {
        return new GLFWErrorCallback(new GLFWErrorCallbackI() {
            @Override public void invoke(int error, long description) {
                stream.println("[AinoCraft GLFW] error " + error);
            }
        });
    }

    public GLFWErrorCallback set() {
        GLFW.glfwSetErrorCallback(this);
        return this;
    }

    @Override public void invoke(int error, long description) {
        if (delegate != null) delegate.invoke(error, description);
    }

    public long address() { return 1L; }
    public void free() { }
}
