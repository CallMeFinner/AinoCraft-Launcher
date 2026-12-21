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

import com.ainsoft.ainocraft.glfw.Bridge;
import java.nio.DoubleBuffer;
import java.nio.FloatBuffer;
import java.nio.IntBuffer;
import org.lwjgl.PointerBuffer;

public final class GLFW {
    public static final int GLFW_VERSION_MAJOR = 3;
    public static final int GLFW_VERSION_MINOR = 4;
    public static final int GLFW_VERSION_REVISION = 0;
    public static final int GLFW_TRUE = 1;
    public static final int GLFW_FALSE = 0;
    public static final int GLFW_RELEASE = 0;
    public static final int GLFW_PRESS = 1;
    public static final int GLFW_REPEAT = 2;
    public static final int GLFW_HAT_CENTERED = 0;
    public static final int GLFW_HAT_UP = 1;
    public static final int GLFW_HAT_RIGHT = 2;
    public static final int GLFW_HAT_DOWN = 4;
    public static final int GLFW_HAT_LEFT = 8;
    public static final int GLFW_HAT_RIGHT_UP = (GLFW_HAT_RIGHT | GLFW_HAT_UP);
    public static final int GLFW_HAT_RIGHT_DOWN = (GLFW_HAT_RIGHT | GLFW_HAT_DOWN);
    public static final int GLFW_HAT_LEFT_UP = (GLFW_HAT_LEFT  | GLFW_HAT_UP);
    public static final int GLFW_HAT_LEFT_DOWN = (GLFW_HAT_LEFT  | GLFW_HAT_DOWN);
    public static final int GLFW_KEY_UNKNOWN = -1;
    public static final int GLFW_KEY_SPACE = 32;
    public static final int GLFW_KEY_APOSTROPHE = 39;
    public static final int GLFW_KEY_COMMA = 44;
    public static final int GLFW_KEY_MINUS = 45;
    public static final int GLFW_KEY_PERIOD = 46;
    public static final int GLFW_KEY_SLASH = 47;
    public static final int GLFW_KEY_0 = 48;
    public static final int GLFW_KEY_1 = 49;
    public static final int GLFW_KEY_2 = 50;
    public static final int GLFW_KEY_3 = 51;
    public static final int GLFW_KEY_4 = 52;
    public static final int GLFW_KEY_5 = 53;
    public static final int GLFW_KEY_6 = 54;
    public static final int GLFW_KEY_7 = 55;
    public static final int GLFW_KEY_8 = 56;
    public static final int GLFW_KEY_9 = 57;
    public static final int GLFW_KEY_SEMICOLON = 59;
    public static final int GLFW_KEY_EQUAL = 61;
    public static final int GLFW_KEY_A = 65;
    public static final int GLFW_KEY_B = 66;
    public static final int GLFW_KEY_C = 67;
    public static final int GLFW_KEY_D = 68;
    public static final int GLFW_KEY_E = 69;
    public static final int GLFW_KEY_F = 70;
    public static final int GLFW_KEY_G = 71;
    public static final int GLFW_KEY_H = 72;
    public static final int GLFW_KEY_I = 73;
    public static final int GLFW_KEY_J = 74;
    public static final int GLFW_KEY_K = 75;
    public static final int GLFW_KEY_L = 76;
    public static final int GLFW_KEY_M = 77;
    public static final int GLFW_KEY_N = 78;
    public static final int GLFW_KEY_O = 79;
    public static final int GLFW_KEY_P = 80;
    public static final int GLFW_KEY_Q = 81;
    public static final int GLFW_KEY_R = 82;
    public static final int GLFW_KEY_S = 83;
    public static final int GLFW_KEY_T = 84;
    public static final int GLFW_KEY_U = 85;
    public static final int GLFW_KEY_V = 86;
    public static final int GLFW_KEY_W = 87;
    public static final int GLFW_KEY_X = 88;
    public static final int GLFW_KEY_Y = 89;
    public static final int GLFW_KEY_Z = 90;
    public static final int GLFW_KEY_LEFT_BRACKET = 91;
    public static final int GLFW_KEY_BACKSLASH = 92;
    public static final int GLFW_KEY_RIGHT_BRACKET = 93;
    public static final int GLFW_KEY_GRAVE_ACCENT = 96;
    public static final int GLFW_KEY_WORLD_1 = 161;
    public static final int GLFW_KEY_WORLD_2 = 162;
    public static final int GLFW_KEY_ESCAPE = 256;
    public static final int GLFW_KEY_ENTER = 257;
    public static final int GLFW_KEY_TAB = 258;
    public static final int GLFW_KEY_BACKSPACE = 259;
    public static final int GLFW_KEY_INSERT = 260;
    public static final int GLFW_KEY_DELETE = 261;
    public static final int GLFW_KEY_RIGHT = 262;
    public static final int GLFW_KEY_LEFT = 263;
    public static final int GLFW_KEY_DOWN = 264;
    public static final int GLFW_KEY_UP = 265;
    public static final int GLFW_KEY_PAGE_UP = 266;
    public static final int GLFW_KEY_PAGE_DOWN = 267;
    public static final int GLFW_KEY_HOME = 268;
    public static final int GLFW_KEY_END = 269;
    public static final int GLFW_KEY_CAPS_LOCK = 280;
    public static final int GLFW_KEY_SCROLL_LOCK = 281;
    public static final int GLFW_KEY_NUM_LOCK = 282;
    public static final int GLFW_KEY_PRINT_SCREEN = 283;
    public static final int GLFW_KEY_PAUSE = 284;
    public static final int GLFW_KEY_F1 = 290;
    public static final int GLFW_KEY_F2 = 291;
    public static final int GLFW_KEY_F3 = 292;
    public static final int GLFW_KEY_F4 = 293;
    public static final int GLFW_KEY_F5 = 294;
    public static final int GLFW_KEY_F6 = 295;
    public static final int GLFW_KEY_F7 = 296;
    public static final int GLFW_KEY_F8 = 297;
    public static final int GLFW_KEY_F9 = 298;
    public static final int GLFW_KEY_F10 = 299;
    public static final int GLFW_KEY_F11 = 300;
    public static final int GLFW_KEY_F12 = 301;
    public static final int GLFW_KEY_F13 = 302;
    public static final int GLFW_KEY_F14 = 303;
    public static final int GLFW_KEY_F15 = 304;
    public static final int GLFW_KEY_F16 = 305;
    public static final int GLFW_KEY_F17 = 306;
    public static final int GLFW_KEY_F18 = 307;
    public static final int GLFW_KEY_F19 = 308;
    public static final int GLFW_KEY_F20 = 309;
    public static final int GLFW_KEY_F21 = 310;
    public static final int GLFW_KEY_F22 = 311;
    public static final int GLFW_KEY_F23 = 312;
    public static final int GLFW_KEY_F24 = 313;
    public static final int GLFW_KEY_F25 = 314;
    public static final int GLFW_KEY_KP_0 = 320;
    public static final int GLFW_KEY_KP_1 = 321;
    public static final int GLFW_KEY_KP_2 = 322;
    public static final int GLFW_KEY_KP_3 = 323;
    public static final int GLFW_KEY_KP_4 = 324;
    public static final int GLFW_KEY_KP_5 = 325;
    public static final int GLFW_KEY_KP_6 = 326;
    public static final int GLFW_KEY_KP_7 = 327;
    public static final int GLFW_KEY_KP_8 = 328;
    public static final int GLFW_KEY_KP_9 = 329;
    public static final int GLFW_KEY_KP_DECIMAL = 330;
    public static final int GLFW_KEY_KP_DIVIDE = 331;
    public static final int GLFW_KEY_KP_MULTIPLY = 332;
    public static final int GLFW_KEY_KP_SUBTRACT = 333;
    public static final int GLFW_KEY_KP_ADD = 334;
    public static final int GLFW_KEY_KP_ENTER = 335;
    public static final int GLFW_KEY_KP_EQUAL = 336;
    public static final int GLFW_KEY_LEFT_SHIFT = 340;
    public static final int GLFW_KEY_LEFT_CONTROL = 341;
    public static final int GLFW_KEY_LEFT_ALT = 342;
    public static final int GLFW_KEY_LEFT_SUPER = 343;
    public static final int GLFW_KEY_RIGHT_SHIFT = 344;
    public static final int GLFW_KEY_RIGHT_CONTROL = 345;
    public static final int GLFW_KEY_RIGHT_ALT = 346;
    public static final int GLFW_KEY_RIGHT_SUPER = 347;
    public static final int GLFW_KEY_MENU = 348;
    public static final int GLFW_KEY_LAST = GLFW_KEY_MENU;
    public static final int GLFW_MOD_SHIFT = 0x1;
    public static final int GLFW_MOD_CONTROL = 0x2;
    public static final int GLFW_MOD_ALT = 0x4;
    public static final int GLFW_MOD_SUPER = 0x8;
    public static final int GLFW_MOD_CAPS_LOCK = 0x10;
    public static final int GLFW_MOD_NUM_LOCK = 0x20;
    public static final int GLFW_MOUSE_BUTTON_1 = 0;
    public static final int GLFW_MOUSE_BUTTON_2 = 1;
    public static final int GLFW_MOUSE_BUTTON_3 = 2;
    public static final int GLFW_MOUSE_BUTTON_4 = 3;
    public static final int GLFW_MOUSE_BUTTON_5 = 4;
    public static final int GLFW_MOUSE_BUTTON_6 = 5;
    public static final int GLFW_MOUSE_BUTTON_7 = 6;
    public static final int GLFW_MOUSE_BUTTON_8 = 7;
    public static final int GLFW_MOUSE_BUTTON_LAST = GLFW_MOUSE_BUTTON_8;
    public static final int GLFW_MOUSE_BUTTON_LEFT = GLFW_MOUSE_BUTTON_1;
    public static final int GLFW_MOUSE_BUTTON_RIGHT = GLFW_MOUSE_BUTTON_2;
    public static final int GLFW_MOUSE_BUTTON_MIDDLE = GLFW_MOUSE_BUTTON_3;
    public static final int GLFW_JOYSTICK_1 = 0;
    public static final int GLFW_JOYSTICK_2 = 1;
    public static final int GLFW_JOYSTICK_3 = 2;
    public static final int GLFW_JOYSTICK_4 = 3;
    public static final int GLFW_JOYSTICK_5 = 4;
    public static final int GLFW_JOYSTICK_6 = 5;
    public static final int GLFW_JOYSTICK_7 = 6;
    public static final int GLFW_JOYSTICK_8 = 7;
    public static final int GLFW_JOYSTICK_9 = 8;
    public static final int GLFW_JOYSTICK_10 = 9;
    public static final int GLFW_JOYSTICK_11 = 10;
    public static final int GLFW_JOYSTICK_12 = 11;
    public static final int GLFW_JOYSTICK_13 = 12;
    public static final int GLFW_JOYSTICK_14 = 13;
    public static final int GLFW_JOYSTICK_15 = 14;
    public static final int GLFW_JOYSTICK_16 = 15;
    public static final int GLFW_JOYSTICK_LAST = GLFW_JOYSTICK_16;
    public static final int GLFW_GAMEPAD_BUTTON_A = 0;
    public static final int GLFW_GAMEPAD_BUTTON_B = 1;
    public static final int GLFW_GAMEPAD_BUTTON_X = 2;
    public static final int GLFW_GAMEPAD_BUTTON_Y = 3;
    public static final int GLFW_GAMEPAD_BUTTON_LEFT_BUMPER = 4;
    public static final int GLFW_GAMEPAD_BUTTON_RIGHT_BUMPER = 5;
    public static final int GLFW_GAMEPAD_BUTTON_BACK = 6;
    public static final int GLFW_GAMEPAD_BUTTON_START = 7;
    public static final int GLFW_GAMEPAD_BUTTON_GUIDE = 8;
    public static final int GLFW_GAMEPAD_BUTTON_LEFT_THUMB = 9;
    public static final int GLFW_GAMEPAD_BUTTON_RIGHT_THUMB = 10;
    public static final int GLFW_GAMEPAD_BUTTON_DPAD_UP = 11;
    public static final int GLFW_GAMEPAD_BUTTON_DPAD_RIGHT = 12;
    public static final int GLFW_GAMEPAD_BUTTON_DPAD_DOWN = 13;
    public static final int GLFW_GAMEPAD_BUTTON_DPAD_LEFT = 14;
    public static final int GLFW_GAMEPAD_BUTTON_LAST = GLFW_GAMEPAD_BUTTON_DPAD_LEFT;
    public static final int GLFW_GAMEPAD_BUTTON_CROSS = GLFW_GAMEPAD_BUTTON_A;
    public static final int GLFW_GAMEPAD_BUTTON_CIRCLE = GLFW_GAMEPAD_BUTTON_B;
    public static final int GLFW_GAMEPAD_BUTTON_SQUARE = GLFW_GAMEPAD_BUTTON_X;
    public static final int GLFW_GAMEPAD_BUTTON_TRIANGLE = GLFW_GAMEPAD_BUTTON_Y;
    public static final int GLFW_GAMEPAD_AXIS_LEFT_X = 0;
    public static final int GLFW_GAMEPAD_AXIS_LEFT_Y = 1;
    public static final int GLFW_GAMEPAD_AXIS_RIGHT_X = 2;
    public static final int GLFW_GAMEPAD_AXIS_RIGHT_Y = 3;
    public static final int GLFW_GAMEPAD_AXIS_LEFT_TRIGGER = 4;
    public static final int GLFW_GAMEPAD_AXIS_RIGHT_TRIGGER = 5;
    public static final int GLFW_GAMEPAD_AXIS_LAST = GLFW_GAMEPAD_AXIS_RIGHT_TRIGGER;
    public static final int GLFW_NO_ERROR = 0;
    public static final int GLFW_NOT_INITIALIZED = 0x10001;
    public static final int GLFW_NO_CURRENT_CONTEXT = 0x10002;
    public static final int GLFW_INVALID_ENUM = 0x10003;
    public static final int GLFW_INVALID_VALUE = 0x10004;
    public static final int GLFW_OUT_OF_MEMORY = 0x10005;
    public static final int GLFW_API_UNAVAILABLE = 0x10006;
    public static final int GLFW_VERSION_UNAVAILABLE = 0x10007;
    public static final int GLFW_PLATFORM_ERROR = 0x10008;
    public static final int GLFW_FORMAT_UNAVAILABLE = 0x10009;
    public static final int GLFW_NO_WINDOW_CONTEXT = 0x1000A;
    public static final int GLFW_CURSOR_UNAVAILABLE = 0x1000B;
    public static final int GLFW_FEATURE_UNAVAILABLE = 0x1000C;
    public static final int GLFW_FEATURE_UNIMPLEMENTED = 0x1000D;
    public static final int GLFW_PLATFORM_UNAVAILABLE = 0x1000E;
    public static final int GLFW_FOCUSED = 0x20001;
    public static final int GLFW_ICONIFIED = 0x20002;
    public static final int GLFW_RESIZABLE = 0x20003;
    public static final int GLFW_VISIBLE = 0x20004;
    public static final int GLFW_DECORATED = 0x20005;
    public static final int GLFW_AUTO_ICONIFY = 0x20006;
    public static final int GLFW_FLOATING = 0x20007;
    public static final int GLFW_MAXIMIZED = 0x20008;
    public static final int GLFW_CENTER_CURSOR = 0x20009;
    public static final int GLFW_TRANSPARENT_FRAMEBUFFER = 0x2000A;
    public static final int GLFW_HOVERED = 0x2000B;
    public static final int GLFW_FOCUS_ON_SHOW = 0x2000C;
    public static final int GLFW_MOUSE_PASSTHROUGH = 0x2000D;
    public static final int GLFW_POSITION_X = 0x2000E;
    public static final int GLFW_POSITION_Y = 0x2000F;
    public static final int GLFW_CURSOR = 0x33001;
    public static final int GLFW_STICKY_KEYS = 0x33002;
    public static final int GLFW_STICKY_MOUSE_BUTTONS = 0x33003;
    public static final int GLFW_LOCK_KEY_MODS = 0x33004;
    public static final int GLFW_RAW_MOUSE_MOTION = 0x33005;
    public static final int GLFW_CURSOR_NORMAL = 0x34001;
    public static final int GLFW_CURSOR_HIDDEN = 0x34002;
    public static final int GLFW_CURSOR_DISABLED = 0x34003;
    public static final int GLFW_CURSOR_CAPTURED = 0x34004;
    public static final int GLFW_ARROW_CURSOR = 0x36001;
    public static final int GLFW_IBEAM_CURSOR = 0x36002;
    public static final int GLFW_CROSSHAIR_CURSOR = 0x36003;
    public static final int GLFW_POINTING_HAND_CURSOR = 0x36004;
    public static final int GLFW_RESIZE_EW_CURSOR = 0x36005;
    public static final int GLFW_RESIZE_NS_CURSOR = 0x36006;
    public static final int GLFW_RESIZE_NWSE_CURSOR = 0x36007;
    public static final int GLFW_RESIZE_NESW_CURSOR = 0x36008;
    public static final int GLFW_RESIZE_ALL_CURSOR = 0x36009;
    public static final int GLFW_NOT_ALLOWED_CURSOR = 0x3600A;
    public static final int GLFW_HRESIZE_CURSOR = GLFW_RESIZE_EW_CURSOR;
    public static final int GLFW_VRESIZE_CURSOR = GLFW_RESIZE_NS_CURSOR;
    public static final int GLFW_HAND_CURSOR = GLFW_POINTING_HAND_CURSOR;
    public static final int GLFW_CONNECTED = 0x40001;
    public static final int GLFW_DISCONNECTED = 0x40002;
    public static final int GLFW_JOYSTICK_HAT_BUTTONS = 0x50001;
    public static final int GLFW_ANGLE_PLATFORM_TYPE = 0x50002;
    public static final int GLFW_ANY_POSITION = 0x80000000;
    public static final int GLFW_PLATFORM = 0x50003;
    public static final int GLFW_COCOA_CHDIR_RESOURCES = 0x51001;
    public static final int GLFW_COCOA_MENUBAR = 0x51002;
    public static final int GLFW_X11_XCB_VULKAN_SURFACE = 0x52001;
    public static final int GLFW_WAYLAND_LIBDECOR = 0x53001;
    public static final int GLFW_ANY_PLATFORM = 0x60000;
    public static final int GLFW_PLATFORM_WIN32 = 0x60001;
    public static final int GLFW_PLATFORM_COCOA = 0x60002;
    public static final int GLFW_PLATFORM_WAYLAND = 0x60003;
    public static final int GLFW_PLATFORM_X11 = 0x60004;
    public static final int GLFW_PLATFORM_NULL = 0x60005;
    public static final int GLFW_DONT_CARE = -1;
    public static final int GLFW_RED_BITS = 0x21001;
    public static final int GLFW_GREEN_BITS = 0x21002;
    public static final int GLFW_BLUE_BITS = 0x21003;
    public static final int GLFW_ALPHA_BITS = 0x21004;
    public static final int GLFW_DEPTH_BITS = 0x21005;
    public static final int GLFW_STENCIL_BITS = 0x21006;
    public static final int GLFW_ACCUM_RED_BITS = 0x21007;
    public static final int GLFW_ACCUM_GREEN_BITS = 0x21008;
    public static final int GLFW_ACCUM_BLUE_BITS = 0x21009;
    public static final int GLFW_ACCUM_ALPHA_BITS = 0x2100A;
    public static final int GLFW_AUX_BUFFERS = 0x2100B;
    public static final int GLFW_STEREO = 0x2100C;
    public static final int GLFW_SAMPLES = 0x2100D;
    public static final int GLFW_SRGB_CAPABLE = 0x2100E;
    public static final int GLFW_REFRESH_RATE = 0x2100F;
    public static final int GLFW_DOUBLEBUFFER = 0x21010;
    public static final int GLFW_CLIENT_API = 0x22001;
    public static final int GLFW_CONTEXT_VERSION_MAJOR = 0x22002;
    public static final int GLFW_CONTEXT_VERSION_MINOR = 0x22003;
    public static final int GLFW_CONTEXT_REVISION = 0x22004;
    public static final int GLFW_CONTEXT_ROBUSTNESS = 0x22005;
    public static final int GLFW_OPENGL_FORWARD_COMPAT = 0x22006;
    public static final int GLFW_CONTEXT_DEBUG = 0x22007;
    public static final int GLFW_OPENGL_DEBUG_CONTEXT = GLFW_CONTEXT_DEBUG;
    public static final int GLFW_OPENGL_PROFILE = 0x22008;
    public static final int GLFW_CONTEXT_RELEASE_BEHAVIOR = 0x22009;
    public static final int GLFW_CONTEXT_NO_ERROR = 0x2200A;
    public static final int GLFW_CONTEXT_CREATION_API = 0x2200B;
    public static final int GLFW_SCALE_TO_MONITOR = 0x2200C;
    public static final int GLFW_COCOA_RETINA_FRAMEBUFFER = 0x23001;
    public static final int GLFW_COCOA_FRAME_NAME = 0x23002;
    public static final int GLFW_COCOA_GRAPHICS_SWITCHING = 0x23003;
    public static final int GLFW_X11_CLASS_NAME = 0x24001;
    public static final int GLFW_X11_INSTANCE_NAME = 0x24002;
    public static final int GLFW_WIN32_KEYBOARD_MENU = 0x25001;
    public static final int GLFW_WAYLAND_APP_ID = 0x26001;
    public static final int GLFW_NO_API = 0;
    public static final int GLFW_OPENGL_API = 0x30001;
    public static final int GLFW_OPENGL_ES_API = 0x30002;
    public static final int GLFW_NO_ROBUSTNESS = 0;
    public static final int GLFW_NO_RESET_NOTIFICATION = 0x31001;
    public static final int GLFW_LOSE_CONTEXT_ON_RESET = 0x31002;
    public static final int GLFW_OPENGL_ANY_PROFILE = 0;
    public static final int GLFW_OPENGL_CORE_PROFILE = 0x32001;
    public static final int GLFW_OPENGL_COMPAT_PROFILE = 0x32002;
    public static final int GLFW_ANY_RELEASE_BEHAVIOR = 0;
    public static final int GLFW_RELEASE_BEHAVIOR_FLUSH = 0x35001;
    public static final int GLFW_RELEASE_BEHAVIOR_NONE = 0x35002;
    public static final int GLFW_NATIVE_CONTEXT_API = 0x36001;
    public static final int GLFW_EGL_CONTEXT_API = 0x36002;
    public static final int GLFW_OSMESA_CONTEXT_API = 0x36003;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_NONE = 0x37001;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_OPENGL = 0x37002;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_OPENGLES = 0x37003;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_D3D9 = 0x37004;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_D3D11 = 0x37005;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_VULKAN = 0x37007;
    public static final int GLFW_ANGLE_PLATFORM_TYPE_METAL = 0x37008;
    public static final int GLFW_WAYLAND_PREFER_LIBDECOR = 0x38001;
    public static final int GLFW_WAYLAND_DISABLE_LIBDECOR = 0x38002;

    public static final long WINDOW = 1L;
    public static final long MONITOR = 2L;

    private static boolean initialized = false;
    private static long startNanos = System.nanoTime();
    private static int cursorMode = GLFW_CURSOR_NORMAL;
    private static final boolean[] KEYS = new boolean[512];
    private static final boolean[] BUTTONS = new boolean[8];
    private static GLFWErrorCallbackI errorCallback;

    static GLFWKeyCallback keyCallback;
    static GLFWCharCallback charCallback;
    static GLFWCharModsCallback charModsCallback;
    static GLFWMouseButtonCallback mouseButtonCallback;
    static GLFWCursorPosCallback cursorPosCallback;
    static GLFWCursorEnterCallback cursorEnterCallback;
    static GLFWScrollCallback scrollCallback;
    static GLFWFramebufferSizeCallback framebufferSizeCallback;
    static GLFWWindowSizeCallback windowSizeCallback;
    static GLFWWindowPosCallback windowPosCallback;
    static GLFWWindowFocusCallback windowFocusCallback;
    static GLFWWindowCloseCallback windowCloseCallback;
    static GLFWWindowRefreshCallback windowRefreshCallback;
    static GLFWWindowIconifyCallback windowIconifyCallback;
    static GLFWWindowMaximizeCallback windowMaximizeCallback;
    static GLFWWindowContentScaleCallback windowContentScaleCallback;
    static GLFWDropCallback dropCallback;

    private GLFW() {
    }

    public static boolean glfwInit() {
        initialized = true;
        startNanos = System.nanoTime();
        return true;
    }

    public static void glfwTerminate() {
        initialized = false;
    }

    public static void glfwInitHint(int hint, int value) {
    }

    public static void glfwDefaultWindowHints() {
    }

    public static void glfwWindowHint(int hint, int value) {
    }

    public static void glfwWindowHintString(int hint, CharSequence value) {
    }

    public static long glfwCreateWindow(int width, int height, CharSequence title,
                                        long monitor, long share) {
        if (width > 0) Bridge.windowWidth = width;
        if (height > 0) Bridge.windowHeight = height;
        Bridge.shouldClose = false;
        return WINDOW;
    }

    public static void glfwDestroyWindow(long window) {
        Bridge.shouldClose = true;
    }

    public static void glfwMakeContextCurrent(long window) {
        // EGL context is created and made current by the bridge
        // before the JVM starts; nothing to do here.
    }

    public static long glfwGetCurrentContext() {
        return WINDOW;
    }

    public static void glfwSwapInterval(int interval) {
    }

    public static void glfwSwapBuffers(long window) {
        Bridge.swapBuffers();
    }

    public static void glfwPollEvents() {
        Bridge.drainEvents();
    }

    public static void glfwWaitEvents() {
        Bridge.drainEvents();
    }

    public static void glfwWaitEventsTimeout(double timeout) {
        Bridge.drainEvents();
    }

    public static void glfwPostEmptyEvent() {
    }

    public static boolean glfwWindowShouldClose(long window) {
        return Bridge.shouldClose;
    }

    public static void glfwSetWindowShouldClose(long window, boolean value) {
        Bridge.shouldClose = value;
    }

    public static void glfwShowWindow(long window) {
    }

    public static void glfwHideWindow(long window) {
    }

    public static void glfwFocusWindow(long window) {
    }

    public static void glfwIconifyWindow(long window) {
    }

    public static void glfwRestoreWindow(long window) {
    }

    public static void glfwMaximizeWindow(long window) {
    }

    public static void glfwSetWindowTitle(long window, CharSequence title) {
    }

    public static void glfwSetWindowIcon(long window, GLFWImage.Buffer images) {
    }

    public static void glfwGetWindowSize(long window, IntBuffer width, IntBuffer height) {
        if (width != null && width.remaining() > 0) width.put(width.position(), Bridge.windowWidth);
        if (height != null && height.remaining() > 0) height.put(height.position(), Bridge.windowHeight);
    }

    public static void glfwSetWindowSize(long window, int width, int height) {
        Bridge.windowWidth = width;
        Bridge.windowHeight = height;
    }

    public static void glfwGetFramebufferSize(long window, IntBuffer width, IntBuffer height) {
        glfwGetWindowSize(window, width, height);
    }

    public static void glfwGetWindowPos(long window, IntBuffer xpos, IntBuffer ypos) {
        if (xpos != null && xpos.remaining() > 0) xpos.put(xpos.position(), 0);
        if (ypos != null && ypos.remaining() > 0) ypos.put(ypos.position(), 0);
    }

    public static void glfwSetWindowPos(long window, int xpos, int ypos) {
    }

    public static void glfwGetWindowContentScale(long window, FloatBuffer xscale, FloatBuffer yscale) {
        if (xscale != null && xscale.remaining() > 0) xscale.put(xscale.position(), 1.0f);
        if (yscale != null && yscale.remaining() > 0) yscale.put(yscale.position(), 1.0f);
    }

    public static int glfwGetWindowAttrib(long window, int attrib) {
        switch (attrib) {
            case GLFW_FOCUSED:
            case GLFW_VISIBLE:
            case GLFW_DECORATED:
                return GLFW_TRUE;
            default:
                return GLFW_FALSE;
        }
    }

    public static void glfwSetWindowAttrib(long window, int attrib, int value) {
    }

    public static void glfwSetWindowSizeLimits(long window, int minwidth, int minheight,
                                               int maxwidth, int maxheight) {
    }

    public static void glfwSetWindowAspectRatio(long window, int numer, int denom) {
    }

    public static long glfwGetPrimaryMonitor() {
        return MONITOR;
    }

    public static PointerBuffer glfwGetMonitors() {
        PointerBuffer buffer = PointerBuffer.allocateDirect(1);
        buffer.put(0, MONITOR);
        return buffer;
    }

    public static GLFWVidMode glfwGetVideoMode(long monitor) {
        return new GLFWVidMode(Bridge.windowWidth, Bridge.windowHeight, 8, 8, 8, 60);
    }

    public static GLFWVidMode.Buffer glfwGetVideoModes(long monitor) {
        return GLFWVidMode.Buffer.of(glfwGetVideoMode(monitor));
    }

    public static void glfwGetMonitorPos(long monitor, IntBuffer xpos, IntBuffer ypos) {
        glfwGetWindowPos(monitor, xpos, ypos);
    }

    public static void glfwGetMonitorContentScale(long monitor, FloatBuffer xscale, FloatBuffer yscale) {
        glfwGetWindowContentScale(monitor, xscale, yscale);
    }

    public static String glfwGetMonitorName(long monitor) {
        return "AinoCraft display";
    }

    public static long glfwGetWindowMonitor(long window) {
        return MONITOR;
    }

    public static void glfwSetWindowMonitor(long window, long monitor, int xpos, int ypos,
                                            int width, int height, int refreshRate) {
        if (width > 0) Bridge.windowWidth = width;
        if (height > 0) Bridge.windowHeight = height;
    }

    public static int glfwGetInputMode(long window, int mode) {
        return mode == GLFW_CURSOR ? cursorMode : GLFW_FALSE;
    }

    public static void glfwSetInputMode(long window, int mode, int value) {
        if (mode == GLFW_CURSOR) cursorMode = value;
    }

    public static boolean glfwRawMouseMotionSupported() {
        return false;
    }

    public static int glfwGetKey(long window, int key) {
        return key >= 0 && key < KEYS.length && KEYS[key] ? GLFW_PRESS : GLFW_RELEASE;
    }

    public static int glfwGetMouseButton(long window, int button) {
        return button >= 0 && button < BUTTONS.length && BUTTONS[button] ? GLFW_PRESS : GLFW_RELEASE;
    }

    public static void glfwGetCursorPos(long window, DoubleBuffer xpos, DoubleBuffer ypos) {
        if (xpos != null && xpos.remaining() > 0) xpos.put(xpos.position(), Bridge.cursorX);
        if (ypos != null && ypos.remaining() > 0) ypos.put(ypos.position(), Bridge.cursorY);
    }

    public static void glfwSetCursorPos(long window, double xpos, double ypos) {
        Bridge.cursorX = xpos;
        Bridge.cursorY = ypos;
    }

    public static long glfwCreateStandardCursor(int shape) {
        return 3L;
    }

    public static long glfwCreateCursor(GLFWImage image, int xhot, int yhot) {
        return 3L;
    }

    public static void glfwDestroyCursor(long cursor) {
    }

    public static void glfwSetCursor(long window, long cursor) {
    }

    public static String glfwGetClipboardString(long window) {
        return Bridge.clipboard;
    }

    public static void glfwSetClipboardString(long window, CharSequence string) {
        Bridge.clipboard = string == null ? "" : string.toString();
    }

    public static double glfwGetTime() {
        return (System.nanoTime() - startNanos) / 1.0e9;
    }

    public static void glfwSetTime(double time) {
        startNanos = System.nanoTime() - (long) (time * 1.0e9);
    }

    public static long glfwGetTimerValue() {
        return System.nanoTime();
    }

    public static long glfwGetTimerFrequency() {
        return 1000000000L;
    }

    public static String glfwGetVersionString() {
        return "3.4.0 AinoCraft stub";
    }

    public static void glfwGetVersion(IntBuffer major, IntBuffer minor, IntBuffer rev) {
        if (major != null && major.remaining() > 0) major.put(major.position(), 3);
        if (minor != null && minor.remaining() > 0) minor.put(minor.position(), 4);
        if (rev != null && rev.remaining() > 0) rev.put(rev.position(), 0);
    }

    public static int glfwGetError(PointerBuffer description) {
        return GLFW_NO_ERROR;
    }

    public static String glfwGetKeyName(int key, int scancode) {
        return null;
    }

    public static int glfwGetKeyScancode(int key) {
        return key;
    }

    public static boolean glfwJoystickPresent(int jid) {
        return false;
    }

    public static String glfwGetJoystickName(int jid) {
        return null;
    }

    public static boolean glfwJoystickIsGamepad(int jid) {
        return false;
    }

    public static boolean glfwVulkanSupported() {
        return false;
    }

    // Input injection used by the bridge/touch layer. Events are
    // queued and delivered on the game thread by glfwPollEvents.
    public static void ainocraftPushKey(final int key, final int scancode,
                                        final int action, final int mods) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                if (key >= 0 && key < KEYS.length) KEYS[key] = action != GLFW_RELEASE;
                if (keyCallback != null) keyCallback.invoke(WINDOW, key, scancode, action, mods);
            }
        });
    }

    public static void ainocraftPushChar(final int codepoint, final int mods) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                if (charCallback != null) charCallback.invoke(WINDOW, codepoint);
                if (charModsCallback != null) charModsCallback.invoke(WINDOW, codepoint, mods);
            }
        });
    }

    public static void ainocraftPushMouseButton(final int button, final int action, final int mods) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                if (button >= 0 && button < BUTTONS.length) BUTTONS[button] = action != GLFW_RELEASE;
                if (mouseButtonCallback != null) mouseButtonCallback.invoke(WINDOW, button, action, mods);
            }
        });
    }

    public static void ainocraftPushCursorPos(final double xpos, final double ypos) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                Bridge.cursorX = xpos;
                Bridge.cursorY = ypos;
                if (cursorPosCallback != null) cursorPosCallback.invoke(WINDOW, xpos, ypos);
            }
        });
    }

    public static void ainocraftPushScroll(final double xoffset, final double yoffset) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                if (scrollCallback != null) scrollCallback.invoke(WINDOW, xoffset, yoffset);
            }
        });
    }

    public static void ainocraftPushResize(final int width, final int height) {
        Bridge.post(new Runnable() {
            @Override public void run() {
                Bridge.windowWidth = width;
                Bridge.windowHeight = height;
                if (windowSizeCallback != null) windowSizeCallback.invoke(WINDOW, width, height);
                if (framebufferSizeCallback != null) framebufferSizeCallback.invoke(WINDOW, width, height);
            }
        });
    }

    // Callback registration. Each setter returns the previous
    // callback, matching LWJGL behavior.
    public static GLFWErrorCallback glfwSetErrorCallback(GLFWErrorCallbackI callback) {
        GLFWErrorCallback previous = GLFWErrorCallback.create(errorCallback);
        errorCallback = callback;
        return previous;
    }

    public static GLFWKeyCallback glfwSetKeyCallback(long window, GLFWKeyCallbackI callback) {
        GLFWKeyCallback previous = keyCallback;
        keyCallback = GLFWKeyCallback.create(callback);
        return previous;
    }

    public static GLFWCharCallback glfwSetCharCallback(long window, GLFWCharCallbackI callback) {
        GLFWCharCallback previous = charCallback;
        charCallback = GLFWCharCallback.create(callback);
        return previous;
    }

    public static GLFWCharModsCallback glfwSetCharModsCallback(long window, GLFWCharModsCallbackI callback) {
        GLFWCharModsCallback previous = charModsCallback;
        charModsCallback = GLFWCharModsCallback.create(callback);
        return previous;
    }

    public static GLFWMouseButtonCallback glfwSetMouseButtonCallback(long window, GLFWMouseButtonCallbackI callback) {
        GLFWMouseButtonCallback previous = mouseButtonCallback;
        mouseButtonCallback = GLFWMouseButtonCallback.create(callback);
        return previous;
    }

    public static GLFWCursorPosCallback glfwSetCursorPosCallback(long window, GLFWCursorPosCallbackI callback) {
        GLFWCursorPosCallback previous = cursorPosCallback;
        cursorPosCallback = GLFWCursorPosCallback.create(callback);
        return previous;
    }

    public static GLFWCursorEnterCallback glfwSetCursorEnterCallback(long window, GLFWCursorEnterCallbackI callback) {
        GLFWCursorEnterCallback previous = cursorEnterCallback;
        cursorEnterCallback = GLFWCursorEnterCallback.create(callback);
        return previous;
    }

    public static GLFWScrollCallback glfwSetScrollCallback(long window, GLFWScrollCallbackI callback) {
        GLFWScrollCallback previous = scrollCallback;
        scrollCallback = GLFWScrollCallback.create(callback);
        return previous;
    }

    public static GLFWFramebufferSizeCallback glfwSetFramebufferSizeCallback(long window, GLFWFramebufferSizeCallbackI callback) {
        GLFWFramebufferSizeCallback previous = framebufferSizeCallback;
        framebufferSizeCallback = GLFWFramebufferSizeCallback.create(callback);
        return previous;
    }

    public static GLFWWindowSizeCallback glfwSetWindowSizeCallback(long window, GLFWWindowSizeCallbackI callback) {
        GLFWWindowSizeCallback previous = windowSizeCallback;
        windowSizeCallback = GLFWWindowSizeCallback.create(callback);
        return previous;
    }

    public static GLFWWindowPosCallback glfwSetWindowPosCallback(long window, GLFWWindowPosCallbackI callback) {
        GLFWWindowPosCallback previous = windowPosCallback;
        windowPosCallback = GLFWWindowPosCallback.create(callback);
        return previous;
    }

    public static GLFWWindowFocusCallback glfwSetWindowFocusCallback(long window, GLFWWindowFocusCallbackI callback) {
        GLFWWindowFocusCallback previous = windowFocusCallback;
        windowFocusCallback = GLFWWindowFocusCallback.create(callback);
        return previous;
    }

    public static GLFWWindowCloseCallback glfwSetWindowCloseCallback(long window, GLFWWindowCloseCallbackI callback) {
        GLFWWindowCloseCallback previous = windowCloseCallback;
        windowCloseCallback = GLFWWindowCloseCallback.create(callback);
        return previous;
    }

    public static GLFWWindowRefreshCallback glfwSetWindowRefreshCallback(long window, GLFWWindowRefreshCallbackI callback) {
        GLFWWindowRefreshCallback previous = windowRefreshCallback;
        windowRefreshCallback = GLFWWindowRefreshCallback.create(callback);
        return previous;
    }

    public static GLFWWindowIconifyCallback glfwSetWindowIconifyCallback(long window, GLFWWindowIconifyCallbackI callback) {
        GLFWWindowIconifyCallback previous = windowIconifyCallback;
        windowIconifyCallback = GLFWWindowIconifyCallback.create(callback);
        return previous;
    }

    public static GLFWWindowMaximizeCallback glfwSetWindowMaximizeCallback(long window, GLFWWindowMaximizeCallbackI callback) {
        GLFWWindowMaximizeCallback previous = windowMaximizeCallback;
        windowMaximizeCallback = GLFWWindowMaximizeCallback.create(callback);
        return previous;
    }

    public static GLFWWindowContentScaleCallback glfwSetWindowContentScaleCallback(long window, GLFWWindowContentScaleCallbackI callback) {
        GLFWWindowContentScaleCallback previous = windowContentScaleCallback;
        windowContentScaleCallback = GLFWWindowContentScaleCallback.create(callback);
        return previous;
    }

    public static GLFWDropCallback glfwSetDropCallback(long window, GLFWDropCallbackI callback) {
        GLFWDropCallback previous = dropCallback;
        dropCallback = GLFWDropCallback.create(callback);
        return previous;
    }

    public static GLFWMonitorCallback glfwSetMonitorCallback(GLFWMonitorCallbackI callback) {
        return null;
    }

    public static GLFWJoystickCallback glfwSetJoystickCallback(GLFWJoystickCallbackI callback) {
        return null;
    }
}
