/*
 * Exit trap + stdio redirect for the in-process JVM.
 *
 * Why this exists: the JVM runs inside our app process (there is
 * no `java` executable to spawn on Android). When Java code calls
 * System.exit(), HotSpot ends by calling the C library exit(),
 * which would kill the whole app. While a JVM run is armed, our
 * exit()/_exit() definitions below intercept that call and jump
 * back to the launch point with the exit code instead.
 *
 * This is our own small shim, written for AinoCraft. It is the
 * "other language only if needed" part of the runtime crate:
 * setjmp/longjmp and symbol interposition cannot be expressed
 * safely in Rust.
 *
 * Fallback if interposition does not bind on a device: the JVM
 * runs in the separate :game process, so a real exit kills only
 * that process and the launcher survives to report it.
 */

#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

static sigjmp_buf trap_point;
static volatile sig_atomic_t trap_armed = 0;
static volatile sig_atomic_t trap_code = 0;

typedef int (*ainocraft_fn)(void *arg);

/*
 * Run fn(arg) with the exit trap armed.
 * Returns fn's return value, or the trapped exit code.
 * *trapped is set to 1 when exit()/_exit() was intercepted.
 */
int ainocraft_run_trapped(ainocraft_fn fn, void *arg, int *trapped) {
    if (sigsetjmp(trap_point, 1) == 0) {
        trap_armed = 1;
        int result = fn(arg);
        trap_armed = 0;
        *trapped = 0;
        return result;
    }
    trap_armed = 0;
    *trapped = 1;
    return (int)trap_code;
}

static _Noreturn void trap_or_real_exit(int code, const char *name) {
    if (trap_armed) {
        trap_code = code;
        siglongjmp(trap_point, 1);
    }
    /* Not armed: behave exactly like the C library. */
    void (*real_fn)(int) = (void (*)(int))dlsym(RTLD_NEXT, name);
    if (real_fn != NULL) {
        real_fn(code);
    }
    _Exit(code);
    __builtin_unreachable();
}

void exit(int code) { trap_or_real_exit(code, "exit"); }

void _exit(int code) { trap_or_real_exit(code, "_exit"); }

/*
 * Redirect stdout+stderr to a file so Java output can be shown on
 * screen afterwards. Returns the saved stdout fd (pass it to
 * ainocraft_restore_stdio), or -1 on failure.
 */
int ainocraft_redirect_stdio(const char *path) {
    int file = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (file < 0) {
        return -1;
    }
    fflush(stdout);
    fflush(stderr);
    int saved = dup(STDOUT_FILENO);
    if (saved < 0) {
        close(file);
        return -1;
    }
    dup2(file, STDOUT_FILENO);
    dup2(file, STDERR_FILENO);
    close(file);
    /* Line-buffered so a killed process still leaves its output. */
    setvbuf(stdout, NULL, _IOLBF, 0);
    setvbuf(stderr, NULL, _IOLBF, 0);
    return saved;
}

void ainocraft_restore_stdio(int saved_stdout) {
    if (saved_stdout < 0) {
        return;
    }
    fflush(stdout);
    fflush(stderr);
    dup2(saved_stdout, STDOUT_FILENO);
    dup2(saved_stdout, STDERR_FILENO);
    close(saved_stdout);
}
