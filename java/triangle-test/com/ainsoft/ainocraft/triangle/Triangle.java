/*
 * AinoCraft triangle test: the Phase 3 gate. Proves the whole
 * chain on device before Minecraft: GLFW stub window, native
 * pack libraries load, GL4ES draws a triangle on the EGL
 * surface, stub swap presents it. Prints AINOCRAFT-TRIANGLE-OK
 * after 300 frames and exits 7 like the Phase 0a proof.
 */
package com.ainsoft.ainocraft.triangle;

import java.io.File;
import org.lwjgl.glfw.GLFW;
import org.lwjgl.glfw.GLFWErrorCallback;

public final class Triangle {
    private static native boolean nativeInit(String gl4esPath);
    private static native void nativeDraw(int width, int height);

    public static void main(String[] args) throws Exception {
        String nativesDir = System.getProperty("ainocraft.nativesDir", ".");
        int width = Integer.getInteger("ainocraft.windowWidth", 1280);
        int height = Integer.getInteger("ainocraft.windowHeight", 720);

        String[] libs = {
            "liblwjgl.so", "liblwjgl_opengl.so", "liblwjgl_stb.so",
            "libopenal.so", "libfreetype.so", "libgl4es_114.so"
        };
        for (String lib : libs) {
            System.load(new File(nativesDir, lib).getAbsolutePath());
            System.out.println("loaded " + lib);
        }

        GLFWErrorCallback.createPrint().set();
        if (!GLFW.glfwInit()) {
            throw new IllegalStateException("glfwInit failed");
        }
        long window = GLFW.glfwCreateWindow(width, height, "AinoCraft triangle", 0, 0);
        GLFW.glfwMakeContextCurrent(window);

        String bridgeLib = System.getProperty("ainocraft.bridgeLib");
        if (bridgeLib != null) {
            System.load(bridgeLib);
        }
        if (!nativeInit(new File(nativesDir, "libgl4es_114.so").getAbsolutePath())) {
            throw new IllegalStateException("GL4ES native init failed");
        }

        long start = System.nanoTime();
        int frames = 300;
        for (int i = 0; i < frames && !GLFW.glfwWindowShouldClose(window); i++) {
            nativeDraw(width, height);
            GLFW.glfwSwapBuffers(window);
            GLFW.glfwPollEvents();
        }
        double seconds = (System.nanoTime() - start) / 1.0e9;
        System.out.println("AINOCRAFT-TRIANGLE-OK frames=" + frames
            + " fps=" + Math.round(frames / seconds));
        System.out.flush();
        GLFW.glfwDestroyWindow(window);
        GLFW.glfwTerminate();
        System.exit(7);
    }
}
