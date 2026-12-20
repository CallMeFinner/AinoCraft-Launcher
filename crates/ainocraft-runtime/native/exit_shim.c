/*
 * Exit trap + stdio redirect for the in-process JVM.
 *
 * Why this exists: the JVM runs inside our app process (there is
 * no `java` executable to spawn on Android). When Java code calls
 * System.exit(), HotSpot ends by calling libc exit()/_exit(),
 * which would kill the whole app.
 *
 * Two Android-specific constraints shape this shim:
 * 1. Android's Bionic linker does not do desktop LD_PRELOAD-style
 *    global symbol interposition across dlopen()'d libraries, so
 *    defining exit() here does not intercept libjvm.so. Instead,
 *    we patch the GOT/PLT slots for `exit` and `_exit` inside
 *    every loaded library under JAVA_HOME using dl_iterate_phdr.
 * 2. JLI_Launch runs JavaMain on a spawned pthread, and HotSpot
 *    can call exit() from any thread. Calling siglongjmp across
 *    threads is undefined behavior (and crashes on ARM64 Bionic).
 *    Instead, we run fn(arg) on a worker pthread and coordinate
 *    completion or trapped exit via a mutex + condvar. The
 *    exiting thread flushes stdio, records the code, signals the
 *    waiter, and exits only itself with pthread_exit(NULL).
 *
 * This is our own small shim, written for AinoCraft.
 */

#define _GNU_SOURCE
#include <dlfcn.h>
#include <elf.h>
#include <fcntl.h>
#include <link.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

typedef int (*ainocraft_fn)(void *arg);
typedef void (*exit_fn_t)(int);

static pthread_mutex_t trap_mutex = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t trap_cond = PTHREAD_COND_INITIALIZER;
static int trap_armed = 0;
static int trap_triggered = 0;
static int trap_finished = 0;
static int trap_code = 0;
static int trap_fn_result = 0;

static exit_fn_t saved_real_exit = NULL;
static exit_fn_t saved_real__exit = NULL;

static int saved_stdout_fd = -1;
static int saved_stderr_fd = -1;

static void handle_trapped_exit(int code, exit_fn_t fallback, const char *name) {
    pthread_mutex_lock(&trap_mutex);
    if (trap_armed) {
        /* Flush all stdio streams before returning control to Rust. */
        fflush(NULL);
        if (!trap_triggered) {
            trap_triggered = 1;
            trap_code = code;
            trap_armed = 0;
            pthread_cond_broadcast(&trap_cond);
        }
        pthread_mutex_unlock(&trap_mutex);
        /* Terminate only the exiting thread so the process survives. */
        pthread_exit(NULL);
    }
    pthread_mutex_unlock(&trap_mutex);

    if (fallback != NULL) {
        fallback(code);
    }
    exit_fn_t next_fn = (exit_fn_t)dlsym(RTLD_NEXT, name);
    if (next_fn != NULL && next_fn != fallback) {
        next_fn(code);
    }
    _Exit(code);
}

static void hook_exit(int code) {
    handle_trapped_exit(code, saved_real_exit, "exit");
}

static void hook__exit(int code) {
    handle_trapped_exit(code, saved_real__exit, "_exit");
}

/* ---------- GOT / PLT patching via dl_iterate_phdr ---------- */

struct hook_ctx {
    const char *prefix;
    int patched;
};

static uintptr_t to_abs_ptr(ElfW(Addr) base, ElfW(Addr) val) {
    return (val >= base) ? (uintptr_t)val : (uintptr_t)(base + val);
}

static int patch_slot(void **slot, void *replacement, exit_fn_t *save_orig) {
    long page_size = sysconf(_SC_PAGESIZE);
    if (page_size <= 0) {
        page_size = 4096;
    }
    uintptr_t addr = (uintptr_t)slot;
    uintptr_t page_start = addr & ~((uintptr_t)page_size - 1);
    if (mprotect((void *)page_start, (size_t)page_size, PROT_READ | PROT_WRITE) != 0) {
        return 0;
    }
    if (*slot == replacement) {
        return 0;
    }
    if (save_orig != NULL && *save_orig == NULL && *slot != NULL) {
        *save_orig = (exit_fn_t)(*slot);
    }
    *slot = replacement;
    return 1;
}

static int process_rela_table(
    ElfW(Addr) base,
    const ElfW(Rela) *table,
    size_t byte_size,
    size_t ent_size,
    const ElfW(Sym) *symtab,
    const char *strtab
) {
    if (table == NULL || byte_size == 0 || symtab == NULL || strtab == NULL) {
        return 0;
    }
    if (ent_size == 0) {
        ent_size = sizeof(ElfW(Rela));
    }
    int count = 0;
    size_t n = byte_size / ent_size;
    for (size_t i = 0; i < n; i++) {
        const ElfW(Rela) *r = (const ElfW(Rela) *)((const char *)table + i * ent_size);
#if defined(__LP64__)
        unsigned long sym_idx = ELF64_R_SYM(r->r_info);
#else
        unsigned long sym_idx = ELF32_R_SYM(r->r_info);
#endif
        const char *name = strtab + symtab[sym_idx].st_name;
        if (strcmp(name, "exit") == 0) {
            void **slot = (void **)(base + r->r_offset);
            count += patch_slot(slot, (void *)hook_exit, &saved_real_exit);
        } else if (strcmp(name, "_exit") == 0) {
            void **slot = (void **)(base + r->r_offset);
            count += patch_slot(slot, (void *)hook__exit, &saved_real__exit);
        }
    }
    return count;
}

static int dl_hook_callback(struct dl_phdr_info *info, size_t size, void *data) {
    (void)size;
    struct hook_ctx *ctx = (struct hook_ctx *)data;
    if (info->dlpi_name == NULL || info->dlpi_name[0] == '\0') {
        return 0;
    }
    if (ctx->prefix != NULL && strstr(info->dlpi_name, ctx->prefix) == NULL) {
        return 0;
    }

    const ElfW(Dyn) *dyn = NULL;
    for (ElfW(Half) i = 0; i < info->dlpi_phnum; i++) {
        if (info->dlpi_phdr[i].p_type == PT_DYNAMIC) {
            dyn = (const ElfW(Dyn) *)(info->dlpi_addr + info->dlpi_phdr[i].p_vaddr);
            break;
        }
    }
    if (dyn == NULL) {
        return 0;
    }

    const char *strtab = NULL;
    const ElfW(Sym) *symtab = NULL;
    const ElfW(Rela) *jmprel = NULL;
    size_t pltrelsz = 0;
    ElfW(Sxword) pltrel_type = 0;
    const ElfW(Rela) *rela = NULL;
    size_t relasz = 0;
    size_t relaent = sizeof(ElfW(Rela));

    for (const ElfW(Dyn) *d = dyn; d->d_tag != DT_NULL; d++) {
        switch (d->d_tag) {
            case DT_STRTAB:
                strtab = (const char *)to_abs_ptr(info->dlpi_addr, d->d_un.d_ptr);
                break;
            case DT_SYMTAB:
                symtab = (const ElfW(Sym) *)to_abs_ptr(info->dlpi_addr, d->d_un.d_ptr);
                break;
            case DT_JMPREL:
                jmprel = (const ElfW(Rela) *)to_abs_ptr(info->dlpi_addr, d->d_un.d_ptr);
                break;
            case DT_PLTRELSZ:
                pltrelsz = (size_t)d->d_un.d_val;
                break;
            case DT_PLTREL:
                pltrel_type = (ElfW(Sxword))d->d_un.d_val;
                break;
            case DT_RELA:
                rela = (const ElfW(Rela) *)to_abs_ptr(info->dlpi_addr, d->d_un.d_ptr);
                break;
            case DT_RELASZ:
                relasz = (size_t)d->d_un.d_val;
                break;
            case DT_RELAENT:
                relaent = (size_t)d->d_un.d_val;
                break;
            default:
                break;
        }
    }

    if (pltrel_type == DT_RELA) {
        ctx->patched += process_rela_table(
            info->dlpi_addr, jmprel, pltrelsz, sizeof(ElfW(Rela)), symtab, strtab
        );
    }
    ctx->patched += process_rela_table(
        info->dlpi_addr, rela, relasz, relaent, symtab, strtab
    );
    return 0;
}

/*
 * Patch GOT/PLT entries for exit() and _exit() in every loaded
 * shared object whose path contains path_prefix (e.g. JAVA_HOME).
 * Returns the number of slots patched.
 */
int ainocraft_install_exit_hooks(const char *path_prefix) {
    struct hook_ctx ctx;
    ctx.prefix = path_prefix;
    ctx.patched = 0;
    dl_iterate_phdr(dl_hook_callback, &ctx);
    return ctx.patched;
}

/* ---------- Thread-safe trapped execution ---------- */

struct worker_args {
    ainocraft_fn fn;
    void *arg;
};

static void *worker_entry(void *raw) {
    struct worker_args *w = (struct worker_args *)raw;
    ainocraft_fn fn = w->fn;
    void *arg = w->arg;
    free(w);

    int result = fn(arg);

    pthread_mutex_lock(&trap_mutex);
    if (!trap_triggered) {
        trap_finished = 1;
        trap_fn_result = result;
        trap_armed = 0;
        pthread_cond_broadcast(&trap_cond);
    }
    pthread_mutex_unlock(&trap_mutex);
    return NULL;
}

/*
 * Run fn(arg) on a worker thread with the exit trap armed.
 * Returns fn's return value, or the trapped exit code.
 * *trapped is set to 1 when exit()/_exit() was intercepted.
 */
int ainocraft_run_trapped(ainocraft_fn fn, void *arg, int *trapped) {
    struct worker_args *w = (struct worker_args *)malloc(sizeof(*w));
    if (w == NULL) {
        *trapped = 0;
        return -1;
    }
    w->fn = fn;
    w->arg = arg;

    pthread_mutex_lock(&trap_mutex);
    trap_armed = 1;
    trap_triggered = 0;
    trap_finished = 0;
    trap_code = 0;
    trap_fn_result = 0;
    pthread_mutex_unlock(&trap_mutex);

    pthread_t thread;
    if (pthread_create(&thread, NULL, worker_entry, w) != 0) {
        free(w);
        pthread_mutex_lock(&trap_mutex);
        trap_armed = 0;
        pthread_mutex_unlock(&trap_mutex);
        *trapped = 0;
        return -1;
    }

    pthread_mutex_lock(&trap_mutex);
    while (!trap_triggered && !trap_finished) {
        pthread_cond_wait(&trap_cond, &trap_mutex);
    }
    int was_trapped = trap_triggered;
    int result = was_trapped ? trap_code : trap_fn_result;
    pthread_mutex_unlock(&trap_mutex);

    if (was_trapped) {
        pthread_detach(thread);
    } else {
        pthread_join(thread, NULL);
    }

    *trapped = was_trapped;
    return result;
}

/* ---------- Stdio redirection ---------- */

/*
 * Redirect stdout+stderr to a file so Java output can be shown on
 * screen afterwards. Returns 0 on success, or -1 on failure.
 */
int ainocraft_redirect_stdio(const char *path) {
    int file = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (file < 0) {
        return -1;
    }
    fflush(stdout);
    fflush(stderr);
    saved_stdout_fd = dup(STDOUT_FILENO);
    saved_stderr_fd = dup(STDERR_FILENO);
    if (saved_stdout_fd < 0 || saved_stderr_fd < 0) {
        if (saved_stdout_fd >= 0) {
            close(saved_stdout_fd);
            saved_stdout_fd = -1;
        }
        if (saved_stderr_fd >= 0) {
            close(saved_stderr_fd);
            saved_stderr_fd = -1;
        }
        close(file);
        return -1;
    }
    dup2(file, STDOUT_FILENO);
    dup2(file, STDERR_FILENO);
    close(file);
    /* Line-buffered so a killed process still leaves its output. */
    setvbuf(stdout, NULL, _IOLBF, 0);
    setvbuf(stderr, NULL, _IOLBF, 0);
    return 0;
}

void ainocraft_restore_stdio(void) {
    fflush(stdout);
    fflush(stderr);
    if (saved_stdout_fd >= 0) {
        dup2(saved_stdout_fd, STDOUT_FILENO);
        close(saved_stdout_fd);
        saved_stdout_fd = -1;
    }
    if (saved_stderr_fd >= 0) {
        dup2(saved_stderr_fd, STDERR_FILENO);
        close(saved_stderr_fd);
        saved_stderr_fd = -1;
    }
}
