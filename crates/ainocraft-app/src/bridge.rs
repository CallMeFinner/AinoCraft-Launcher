//! Thin JNI bridge to Android framework calls Rust cannot make
//! directly: starting the :game activity, reading the hello.jar
//! asset, and finishing/killing the game process. No launcher
//! logic lives here or in the Java activity stubs.

#[cfg(not(target_os = "android"))]
use std::path::PathBuf;

#[cfg(target_os = "android")]
mod android {
    use std::path::PathBuf;
    use std::sync::OnceLock;

    use jni::objects::{JObject, JValue};
    use jni::JavaVM;
    use winit::platform::android::activity::AndroidApp;

    static ANDROID_APP: OnceLock<AndroidApp> = OnceLock::new();

    pub fn store_android_app(app: AndroidApp) {
        let _ = ANDROID_APP.set(app);
    }

    fn android_app() -> Result<&'static AndroidApp, String> {
        ANDROID_APP
            .get()
            .ok_or_else(|| "AndroidApp not stored yet".to_string())
    }

    pub fn files_dir() -> Result<PathBuf, String> {
        android_app()?
            .internal_data_path()
            .ok_or_else(|| "no internal data path".to_string())
    }

    /// Attach this thread to the Android VM and run `work` with an
    /// env plus the activity object.
    fn with_env<T>(
        work: impl FnOnce(&mut jni::JNIEnv, &JObject) -> Result<T, String>,
    ) -> Result<T, String> {
        let app = android_app()?;
        // SAFETY: vm_as_ptr/activity_as_ptr come from android-activity
        // and stay valid for the process lifetime.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }
            .map_err(|e| format!("JavaVM::from_raw: {e}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| format!("attach_current_thread: {e}"))?;
        // SAFETY: activity_as_ptr is the NativeActivity jobject.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let result = work(&mut env, &activity);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
            return Err("Java exception (see logcat)".to_string());
        }
        result
    }

    /// Start GameActivity, which the manifest places in the
    /// separate :game process.
    pub fn start_game_activity() -> Result<(), String> {
        with_env(|env, activity| {
            // Our own classes need the activity's class loader;
            // FindClass from a native thread only sees system classes.
            let class_loader = env
                .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])
                .map_err(|e| format!("getClassLoader: {e}"))?
                .l()
                .map_err(|e| format!("getClassLoader result: {e}"))?;
            let class_name = env
                .new_string("com.ainsoft.ainocraft.GameActivity")
                .map_err(|e| format!("new_string: {e}"))?;
            let game_class = env
                .call_method(
                    &class_loader,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    &[JValue::Object(&class_name)],
                )
                .map_err(|e| format!("loadClass GameActivity: {e}"))?
                .l()
                .map_err(|e| format!("loadClass result: {e}"))?;

            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|e| format!("find Intent: {e}"))?;
            let intent = env
                .new_object(
                    intent_class,
                    "(Landroid/content/Context;Ljava/lang/Class;)V",
                    &[JValue::Object(activity), JValue::Object(&game_class)],
                )
                .map_err(|e| format!("new Intent: {e}"))?;
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|e| format!("startActivity: {e}"))?;
            Ok(())
        })
    }

    /// Read a packaged asset (hello.jar) fully into memory.
    pub fn read_asset(name: &str) -> Result<Vec<u8>, String> {
        with_env(|env, activity| {
            let assets = env
                .call_method(
                    activity,
                    "getAssets",
                    "()Landroid/content/res/AssetManager;",
                    &[],
                )
                .map_err(|e| format!("getAssets: {e}"))?
                .l()
                .map_err(|e| format!("getAssets result: {e}"))?;
            let name_string = env
                .new_string(name)
                .map_err(|e| format!("new_string: {e}"))?;
            let stream = env
                .call_method(
                    &assets,
                    "open",
                    "(Ljava/lang/String;)Ljava/io/InputStream;",
                    &[JValue::Object(&name_string)],
                )
                .map_err(|e| format!("assets.open({name}): {e}"))?
                .l()
                .map_err(|e| format!("assets.open result: {e}"))?;

            let mut bytes = Vec::new();
            loop {
                let buffer = env
                    .new_byte_array(8192)
                    .map_err(|e| format!("new_byte_array: {e}"))?;
                let read = env
                    .call_method(&stream, "read", "([B)I", &[JValue::Object(&buffer)])
                    .map_err(|e| format!("stream.read: {e}"))?
                    .i()
                    .map_err(|e| format!("stream.read result: {e}"))?;
                if read <= 0 {
                    break;
                }
                let mut chunk = vec![0i8; read as usize];
                env.get_byte_array_region(&buffer, 0, &mut chunk)
                    .map_err(|e| format!("get_byte_array_region: {e}"))?;
                bytes.extend(chunk.iter().map(|byte| *byte as u8));
            }
            Ok(bytes)
        })
    }

    /// Finish this activity and kill this process. Used by the
    /// :game process after a run so the next run starts from a
    /// completely fresh process (a JVM cannot restart in-process).
    pub fn finish_and_kill_process() {
        let _ = with_env(|env, activity| {
            env.call_method(activity, "finish", "()V", &[])
                .map_err(|e| format!("finish: {e}"))?;
            let process_class = env
                .find_class("android/os/Process")
                .map_err(|e| format!("find Process: {e}"))?;
            let pid = env
                .call_static_method(process_class, "myPid", "()I", &[])
                .map_err(|e| format!("myPid: {e}"))?
                .i()
                .map_err(|e| format!("myPid result: {e}"))?;
            let process_class = env
                .find_class("android/os/Process")
                .map_err(|e| format!("find Process: {e}"))?;
            env.call_static_method(process_class, "killProcess", "(I)V", &[JValue::Int(pid)])
                .map_err(|e| format!("killProcess: {e}"))?;
            Ok(())
        });
    }
}

#[cfg(target_os = "android")]
pub use android::{
    files_dir, finish_and_kill_process, read_asset, start_game_activity, store_android_app,
};

#[cfg(not(target_os = "android"))]
pub fn files_dir() -> Result<PathBuf, String> {
    Ok(std::env::temp_dir().join("ainocraft"))
}

#[cfg(not(target_os = "android"))]
pub fn start_game_activity() -> Result<(), String> {
    Err("game activity only exists on Android".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn read_asset(_name: &str) -> Result<Vec<u8>, String> {
    Err("assets only exist on Android".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn finish_and_kill_process() {}
