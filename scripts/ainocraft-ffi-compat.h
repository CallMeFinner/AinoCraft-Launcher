/* AinoCraft patch: LWJGL generated libffi bindings reference x86 ABI
 * constants that aarch64 libffi does not define. They are only used
 * on Windows/x86 paths; give them distinct negative values so they
 * can never alias a real aarch64 ABI (FFI_SYSV=1, FFI_WIN64=2). */
#ifndef AINOCRAFT_FFI_COMPAT_H
#define AINOCRAFT_FFI_COMPAT_H
#define FFI_GNUW64 (-1)
#define FFI_UNIX64 (-2)
#define FFI_EFI64 (-3)
#define FFI_STDCALL (-4)
#define FFI_THISCALL (-5)
#define FFI_FASTCALL (-6)
#define FFI_MS_CDECL (-7)
#define FFI_PASCAL (-8)
#define FFI_REGISTER (-9)
#define FFI_MS_ABI (-10)
#define FFI_VFP (-11)
#endif
