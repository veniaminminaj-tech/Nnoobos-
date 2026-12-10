# KolibriX Win64 compatibility layer

Target: **x86_64 (PE32+)**.

This directory tracks upstream reference implementations for a future Win64 compatibility layer. These are **source references, not ready-to-load KolibriX DLL binaries**. Wine's DLL sources depend on Wine's loader, server, Unix-side support libraries, and host-kernel services; they cannot be copied into the KolibriX image and expected to run unchanged.

## Upstream source map

All primary references below are from the Wine source tree:

| Windows module | Upstream source directory | Initial responsibility |
|---|---|---|
| ntdll.dll | https://github.com/wine-mirror/wine/tree/master/dlls/ntdll | NT runtime and low-level user-mode services |
| kernel32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/kernel32 | Files, processes, memory, threads, synchronization |
| user32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/user32 | Windows, messages, input, controls |
| gdi32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/gdi32 | 2D drawing, fonts, device contexts |
| advapi32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/advapi32 | Registry and security APIs |
| shell32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/shell32 | Shell and file-manager APIs |
| ole32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/ole32 | COM infrastructure |
| comdlg32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/comdlg32 | Common dialogs |
| ws2_32.dll | https://github.com/wine-mirror/wine/tree/master/dlls/ws2_32 | Winsock networking API |
| ucrtbase.dll | https://github.com/wine-mirror/wine/tree/master/dlls/ucrtbase | C runtime |

Additional dependencies to investigate: `kernelbase.dll`, `win32u.dll`, API-set contracts, and the PE32+ loader.

## Integration plan

1. Implement and test a PE32+ image loader for x86_64.
2. Define a stable KolibriX syscall boundary for user-mode services.
3. Add a DLL module/exports registry and import resolution.
4. Implement a small, documented subset of `ntdll` and `kernel32` first.
5. Add GUI, graphics, networking, COM, shell, and C runtime APIs incrementally.
6. Build native KolibriX DLLs and test them with small PE32+ test programs in QEMU.

## Licensing and provenance

Wine is free software distributed under the GNU LGPL. Before copying or adapting any upstream source file, preserve its copyright and license notices, include the applicable license text, and record the upstream file and revision. Review each file's own header because licensing can vary by file. Do not represent upstream source as original KolibriX code.

## Current status

This manifest only records upstream locations and the integration plan. It does not claim that these DLLs have been ported, compiled, or are loadable by KolibriX yet.
