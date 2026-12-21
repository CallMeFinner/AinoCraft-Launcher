/* AinoCraft GLFW stub: see GLFW.java header. */
package org.lwjgl.glfw;

import java.nio.ByteBuffer;

public class GLFWImage {
    private int width;
    private int height;
    private ByteBuffer pixels;

    public static GLFWImage malloc() { return new GLFWImage(); }
    public static GLFWImage create() { return new GLFWImage(); }

    public GLFWImage set(int width, int height, ByteBuffer pixels) {
        this.width = width;
        this.height = height;
        this.pixels = pixels;
        return this;
    }

    public int width() { return width; }
    public int height() { return height; }
    public ByteBuffer pixels() { return pixels; }
    public void free() { }

    public static class Buffer {
        private final GLFWImage[] images;
        private Buffer(int capacity) { this.images = new GLFWImage[capacity]; }
        public static Buffer malloc(int capacity) { return new Buffer(capacity); }
        public static Buffer create(int capacity) { return new Buffer(capacity); }
        public Buffer put(int index, GLFWImage image) { images[index] = image; return this; }
        public GLFWImage get(int index) { return images[index]; }
        public Buffer flip() { return this; }
        public int capacity() { return images.length; }
        public void free() { }
    }
}
