/* AinoCraft GLFW stub: see GLFW.java header. */
package org.lwjgl.glfw;

public class GLFWVidMode {
    private final int width, height, redBits, greenBits, blueBits, refreshRate;

    public GLFWVidMode(int width, int height, int redBits, int greenBits,
                       int blueBits, int refreshRate) {
        this.width = width;
        this.height = height;
        this.redBits = redBits;
        this.greenBits = greenBits;
        this.blueBits = blueBits;
        this.refreshRate = refreshRate;
    }

    public int width() { return width; }
    public int height() { return height; }
    public int redBits() { return redBits; }
    public int greenBits() { return greenBits; }
    public int blueBits() { return blueBits; }
    public int refreshRate() { return refreshRate; }

    public static GLFWVidMode create(long address) {
        return GLFW.glfwGetVideoMode(GLFW.MONITOR);
    }

    public static class Buffer {
        private final GLFWVidMode[] modes;
        private Buffer(GLFWVidMode[] modes) { this.modes = modes; }
        static Buffer of(GLFWVidMode mode) { return new Buffer(new GLFWVidMode[] {mode}); }
        public int capacity() { return modes.length; }
        public int remaining() { return modes.length; }
        public GLFWVidMode get(int index) { return modes[index]; }
    }
}
