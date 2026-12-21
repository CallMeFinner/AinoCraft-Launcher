/*
 * Compile-only stand-in for org.lwjgl.PointerBuffer so the GLFW
 * stub and triangle test compile without the LWJGL core jar.
 * At Minecraft runtime the real class comes from LWJGL core;
 * this copy is only packaged into triangle.jar, never into the
 * stub jar.
 */
package org.lwjgl;

public class PointerBuffer {
    private final long[] data;

    private PointerBuffer(int capacity) {
        this.data = new long[capacity];
    }

    public static PointerBuffer allocateDirect(int capacity) {
        return new PointerBuffer(capacity);
    }

    public PointerBuffer put(int index, long value) {
        data[index] = value;
        return this;
    }

    public long get(int index) {
        return data[index];
    }

    public int capacity() {
        return data.length;
    }

    public int remaining() {
        return data.length;
    }
}
