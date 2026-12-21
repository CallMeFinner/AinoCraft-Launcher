# AinoCraft GLFW stub

Pure-Java window/input layer with the LWJGL GLFW API surface
Minecraft calls. Written for AinoCraft-Launcher; no native
`libglfw.so` exists on Android. The Rust bridge owns the Android
surface and EGL context, feeds touch input through
`GLFW.ainocraftPush*` event methods, and implements
`Bridge.nativeSwapBuffers()` for EGL swap. Window size comes
from `-Dainocraft.windowWidth/Height` or `glfwCreateWindow`.

API names and constant values follow the GLFW specification as
exposed by LWJGL (BSD 3-Clause, see root NOTICE.md). Build with
`scripts/build-glfw-stub.sh`; the jar replaces the LWJGL glfw
jar on the game classpath.
