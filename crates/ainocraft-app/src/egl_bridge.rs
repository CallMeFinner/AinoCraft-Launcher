//! Surface/EGL bridge for the game process.
//!
//! Minecraft renders OpenGL through GL4ES on an OpenGL ES 2
//! context. The Android surface belongs to the winit window; this
//! module takes its ANativeWindow, creates the EGL display,
//! config, context, and window surface on the game thread before
//! the JVM starts, and swaps buffers when the GLFW stub jar calls
//! `Bridge.nativeSwapBuffers()` from Java.
//!
//! EGL is loaded with dlopen so desktop builds and the launcher
//! process never link it. The wgpu checker UI must release the
//! surface before EGL takes it: one surface, one owner at a time.

use std::sync::Mutex;

#[derive(Default)]
struct BridgeState {
    native_window: usize,
    width: u32,
    height: u32,
    #[cfg(target_os = "android")]
    egl: Option<android::Egl>,
}

static STATE: Mutex<BridgeState> = Mutex::new(BridgeState {
    native_window: 0,
    width: 0,
    height: 0,
    #[cfg(target_os = "android")]
    egl: None,
});

/// Record the current ANativeWindow (0 clears it on suspend).
pub fn set_native_window(window: usize, width: u32, height: u32) {
    if let Ok(mut state) = STATE.lock() {
        state.native_window = window;
        state.width = width;
        state.height = height;
    }
}

/// Current surface size, for the GLFW stub window size.
pub fn window_size() -> (u32, u32) {
    STATE
        .lock()
        .map(|state| (state.width, state.height))
        .unwrap_or((0, 0))
}

/// Create the EGL context + surface and make it current on this
/// (game) thread. Call after the checker UI releases the surface
/// and before starting the JVM.
#[cfg(target_os = "android")]
pub fn init_egl() -> Result<String, String> {
    let mut state = STATE.lock().map_err(|_| "egl bridge lock poisoned")?;
    if state.native_window == 0 {
        return Err("no Android surface yet (window not resumed)".to_string());
    }
    if state.egl.is_some() {
        return Ok("EGL already initialized".to_string());
    }
    let egl = android::Egl::new(state.native_window)?;
    let info = format!(
        "EGL ready: {}x{} GLES2 context current on game thread",
        state.width, state.height
    );
    state.egl = Some(egl);
    Ok(info)
}

#[cfg(not(target_os = "android"))]
pub fn init_egl() -> Result<String, String> {
    Err("EGL bridge only exists on Android".to_string())
}

/// Swap the EGL window surface. Called from Java through the JNI
/// export below, on the game thread that owns the context.
pub fn swap_buffers() -> bool {
    #[cfg(target_os = "android")]
    {
        if let Ok(state) = STATE.lock() {
            if let Some(egl) = &state.egl {
                return egl.swap_buffers();
            }
        }
        false
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Tear EGL down (surface lost / game exiting).
pub fn shutdown() {
    if let Ok(mut state) = STATE.lock() {
        #[cfg(target_os = "android")]
        {
            state.egl = None;
        }
        state.native_window = 0;
    }
}

/// JNI entry for `com.ainsoft.ainocraft.glfw.Bridge.nativeSwapBuffers`.
/// The stub jar loads this library through the
/// `ainocraft.bridgeLib` system property before first use.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_ainsoft_ainocraft_glfw_Bridge_nativeSwapBuffers(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    let _ = swap_buffers();
}

#[cfg(target_os = "android")]
mod android {
    use std::ffi::{c_int, c_void};

    type EglDisplay = *mut c_void;
    type EglConfig = *mut c_void;
    type EglContext = *mut c_void;
    type EglSurface = *mut c_void;

    const EGL_DEFAULT_DISPLAY: *mut c_void = std::ptr::null_mut();
    const EGL_NO_CONTEXT: EglContext = std::ptr::null_mut();
    const EGL_NO_SURFACE: EglSurface = std::ptr::null_mut();
    const EGL_NONE: c_int = 0x3038;
    const EGL_SURFACE_TYPE: c_int = 0x3033;
    const EGL_WINDOW_BIT: c_int = 0x0004;
    const EGL_RENDERABLE_TYPE: c_int = 0x3040;
    const EGL_OPENGL_ES2_BIT: c_int = 0x0004;
    const EGL_RED_SIZE: c_int = 0x3024;
    const EGL_GREEN_SIZE: c_int = 0x3023;
    const EGL_BLUE_SIZE: c_int = 0x3022;
    const EGL_ALPHA_SIZE: c_int = 0x3021;
    const EGL_DEPTH_SIZE: c_int = 0x3025;
    const EGL_STENCIL_SIZE: c_int = 0x3026;
    const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;
    const EGL_TRUE: u32 = 1;

    type FnGetDisplay = unsafe extern "C" fn(*mut c_void) -> EglDisplay;
    type FnInitialize = unsafe extern "C" fn(EglDisplay, *mut c_int, *mut c_int) -> u32;
    type FnChooseConfig =
        unsafe extern "C" fn(EglDisplay, *const c_int, *mut EglConfig, c_int, *mut c_int) -> u32;
    type FnCreateContext =
        unsafe extern "C" fn(EglDisplay, EglConfig, EglContext, *const c_int) -> EglContext;
    type FnCreateWindowSurface =
        unsafe extern "C" fn(EglDisplay, EglConfig, *mut c_void, *const c_int) -> EglSurface;
    type FnMakeCurrent =
        unsafe extern "C" fn(EglDisplay, EglSurface, EglSurface, EglContext) -> u32;
    type FnSwapBuffers = unsafe extern "C" fn(EglDisplay, EglSurface) -> u32;
    type FnDestroySurface = unsafe extern "C" fn(EglDisplay, EglSurface) -> u32;
    type FnDestroyContext = unsafe extern "C" fn(EglDisplay, EglContext) -> u32;
    type FnTerminate = unsafe extern "C" fn(EglDisplay) -> u32;
    type FnGetError = unsafe extern "C" fn() -> c_int;

    pub struct Egl {
        _library: libloading::Library,
        display: EglDisplay,
        context: EglContext,
        surface: EglSurface,
        swap_buffers_fn: FnSwapBuffers,
        destroy_surface_fn: FnDestroySurface,
        destroy_context_fn: FnDestroyContext,
        terminate_fn: FnTerminate,
    }

    // SAFETY: EGL handles are only used under the bridge mutex,
    // and make-current/swap happen on the game thread.
    unsafe impl Send for Egl {}

    impl Egl {
        pub fn new(native_window: usize) -> Result<Self, String> {
            // SAFETY: libEGL.so is the Android system EGL library.
            let library = unsafe { libloading::Library::new("libEGL.so") }
                .map_err(|e| format!("load libEGL.so: {e}"))?;
            // SAFETY: symbol names/signatures are the EGL 1.4 API.
            unsafe {
                let get_display: libloading::Symbol<FnGetDisplay> = library
                    .get(b"eglGetDisplay\0")
                    .map_err(|e| format!("eglGetDisplay: {e}"))?;
                let initialize: libloading::Symbol<FnInitialize> = library
                    .get(b"eglInitialize\0")
                    .map_err(|e| format!("eglInitialize: {e}"))?;
                let choose_config: libloading::Symbol<FnChooseConfig> = library
                    .get(b"eglChooseConfig\0")
                    .map_err(|e| format!("eglChooseConfig: {e}"))?;
                let create_context: libloading::Symbol<FnCreateContext> = library
                    .get(b"eglCreateContext\0")
                    .map_err(|e| format!("eglCreateContext: {e}"))?;
                let create_window_surface: libloading::Symbol<FnCreateWindowSurface> = library
                    .get(b"eglCreateWindowSurface\0")
                    .map_err(|e| format!("eglCreateWindowSurface: {e}"))?;
                let make_current: libloading::Symbol<FnMakeCurrent> = library
                    .get(b"eglMakeCurrent\0")
                    .map_err(|e| format!("eglMakeCurrent: {e}"))?;
                let swap_buffers_fn: FnSwapBuffers = *library
                    .get(b"eglSwapBuffers\0")
                    .map_err(|e| format!("eglSwapBuffers: {e}"))?;
                let destroy_surface_fn: FnDestroySurface = *library
                    .get(b"eglDestroySurface\0")
                    .map_err(|e| format!("eglDestroySurface: {e}"))?;
                let destroy_context_fn: FnDestroyContext = *library
                    .get(b"eglDestroyContext\0")
                    .map_err(|e| format!("eglDestroyContext: {e}"))?;
                let terminate_fn: FnTerminate = *library
                    .get(b"eglTerminate\0")
                    .map_err(|e| format!("eglTerminate: {e}"))?;
                let get_error: libloading::Symbol<FnGetError> = library
                    .get(b"eglGetError\0")
                    .map_err(|e| format!("eglGetError: {e}"))?;

                let display = get_display(EGL_DEFAULT_DISPLAY);
                if display.is_null() {
                    return Err(format!("eglGetDisplay failed: {:#x}", get_error()));
                }
                let (mut major, mut minor) = (0, 0);
                if initialize(display, &mut major, &mut minor) != EGL_TRUE {
                    return Err(format!("eglInitialize failed: {:#x}", get_error()));
                }
                let config_attribs: [c_int; 19] = [
                    EGL_SURFACE_TYPE,
                    EGL_WINDOW_BIT,
                    EGL_RENDERABLE_TYPE,
                    EGL_OPENGL_ES2_BIT,
                    EGL_RED_SIZE,
                    8,
                    EGL_GREEN_SIZE,
                    8,
                    EGL_BLUE_SIZE,
                    8,
                    EGL_ALPHA_SIZE,
                    8,
                    EGL_DEPTH_SIZE,
                    24,
                    EGL_STENCIL_SIZE,
                    8,
                    EGL_NONE,
                    0,
                    0,
                ];
                let mut config: EglConfig = std::ptr::null_mut();
                let mut num_configs: c_int = 0;
                if choose_config(
                    display,
                    config_attribs.as_ptr(),
                    &mut config,
                    1,
                    &mut num_configs,
                ) != EGL_TRUE
                    || num_configs < 1
                {
                    return Err(format!("eglChooseConfig failed: {:#x}", get_error()));
                }
                let context_attribs: [c_int; 3] = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];
                let context =
                    create_context(display, config, EGL_NO_CONTEXT, context_attribs.as_ptr());
                if context.is_null() {
                    return Err(format!("eglCreateContext failed: {:#x}", get_error()));
                }
                let surface = create_window_surface(
                    display,
                    config,
                    native_window as *mut c_void,
                    std::ptr::null(),
                );
                if surface.is_null() {
                    return Err(format!("eglCreateWindowSurface failed: {:#x}", get_error()));
                }
                if make_current(display, surface, surface, context) != EGL_TRUE {
                    return Err(format!("eglMakeCurrent failed: {:#x}", get_error()));
                }
                Ok(Self {
                    _library: library,
                    display,
                    context,
                    surface,
                    swap_buffers_fn,
                    destroy_surface_fn,
                    destroy_context_fn,
                    terminate_fn,
                })
            }
        }

        pub fn swap_buffers(&self) -> bool {
            // SAFETY: handles were created in new() and stay valid
            // until Drop; called under the bridge mutex.
            unsafe { (self.swap_buffers_fn)(self.display, self.surface) == EGL_TRUE }
        }
    }

    impl Drop for Egl {
        fn drop(&mut self) {
            // SAFETY: reverse order of creation in new().
            unsafe {
                (self.destroy_surface_fn)(self.display, self.surface);
                (self.destroy_context_fn)(self.display, self.context);
                (self.terminate_fn)(self.display);
            }
            let _ = EGL_NO_SURFACE;
        }
    }
}

/// Triangle test GL state: GL4ES library + resolved entry points.
#[cfg(target_os = "android")]
mod triangle {
    use std::ffi::{c_float, c_int, c_uint};
    use std::sync::Mutex;

    pub struct Gl {
        _library: libloading::Library,
        viewport: unsafe extern "C" fn(c_int, c_int, c_int, c_int),
        clear_color: unsafe extern "C" fn(c_float, c_float, c_float, c_float),
        clear: unsafe extern "C" fn(c_uint),
        begin: unsafe extern "C" fn(c_uint),
        end: unsafe extern "C" fn(),
        color3f: unsafe extern "C" fn(c_float, c_float, c_float),
        vertex2f: unsafe extern "C" fn(c_float, c_float),
    }

    // SAFETY: only used under the mutex on the game thread.
    unsafe impl Send for Gl {}

    pub static GL: Mutex<Option<Gl>> = Mutex::new(None);

    const GL_TRIANGLES: c_uint = 0x0004;
    const GL_COLOR_BUFFER_BIT: c_uint = 0x4000;
    const GL_DEPTH_BUFFER_BIT: c_uint = 0x0100;

    pub fn init(gl4es_path: &str) -> bool {
        // SAFETY: path comes from the verified native pack.
        let library = match unsafe { libloading::Library::new(gl4es_path) } {
            Ok(library) => library,
            Err(_) => return false,
        };
        // SAFETY: GL4ES exports the desktop GL entry points.
        unsafe {
            macro_rules! sym {
                ($name:literal) => {
                    match library.get(concat!($name, "\0").as_bytes()) {
                        Ok(symbol) => *symbol,
                        Err(_) => return false,
                    }
                };
            }
            let gl = Gl {
                viewport: sym!("glViewport"),
                clear_color: sym!("glClearColor"),
                clear: sym!("glClear"),
                begin: sym!("glBegin"),
                end: sym!("glEnd"),
                color3f: sym!("glColor3f"),
                vertex2f: sym!("glVertex2f"),
                _library: library,
            };
            if let Ok(mut slot) = GL.lock() {
                *slot = Some(gl);
                true
            } else {
                false
            }
        }
    }

    pub fn draw(width: i32, height: i32) {
        if let Ok(slot) = GL.lock() {
            if let Some(gl) = slot.as_ref() {
                // SAFETY: context current on this thread (init_egl
                // ran before JVM start on the same game thread).
                unsafe {
                    (gl.viewport)(0, 0, width, height);
                    (gl.clear_color)(0.05, 0.08, 0.12, 1.0);
                    (gl.clear)(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
                    (gl.begin)(GL_TRIANGLES);
                    (gl.color3f)(1.0, 0.25, 0.25);
                    (gl.vertex2f)(0.0, 0.7);
                    (gl.color3f)(0.25, 1.0, 0.4);
                    (gl.vertex2f)(-0.7, -0.6);
                    (gl.color3f)(0.3, 0.5, 1.0);
                    (gl.vertex2f)(0.7, -0.6);
                    (gl.end)();
                }
            }
        }
    }
}

/// JNI: Triangle.nativeInit(String gl4esPath) -> boolean
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_ainsoft_ainocraft_triangle_Triangle_nativeInit(
    env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    path: *mut std::ffi::c_void,
) -> u8 {
    // SAFETY: env/path are live JNI arguments for this call.
    let path = unsafe {
        let mut env = match jni::JNIEnv::from_raw(env.cast()) {
            Ok(env) => env,
            Err(_) => return 0,
        };
        let jstring = jni::objects::JString::from_raw(path.cast());
        let owned = match env.get_string(&jstring) {
            Ok(java_str) => java_str.to_string_lossy().into_owned(),
            Err(_) => return 0,
        };
        owned
    };
    u8::from(triangle::init(&path))
}

/// JNI: Triangle.nativeDraw(int width, int height)
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_ainsoft_ainocraft_triangle_Triangle_nativeDraw(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    width: i32,
    height: i32,
) {
    triangle::draw(width, height);
}
