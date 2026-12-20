package com.ainsoft.ainocraft;

import android.app.NativeActivity;

/**
 * Game-process activity (android:process=":game" in the manifest).
 * The JVM runs in this process so a game crash or System.exit can
 * never take the launcher down. All logic is in the Rust library.
 */
public class GameActivity extends NativeActivity {
}
