# KXEX format v1

KXEX is a KolibriX executable container for x86_64 PE32+ input files.

## Header (44 bytes, little-endian)

| Offset | Size | Field |
|---:|---:|---|
| 0 | 4 | ASCII magic `KXEX` |
| 4 | 2 | Format version (1) |
| 6 | 2 | Architecture (1 = x86_64) |
| 8 | 4 | Flags (bit 0 = original PE payload preserved) |
| 12 | 4 | Header size (44) |
| 16 | 8 | Payload size |
| 24 | 4 | PE entry-point RVA |
| 28 | 4 | PE image size |
| 32 | 8 | Preferred image base |
| 40 | 2 | PE section count |
| 42 | 2 | Reserved, zero |
| 44 | variable | Original PE32+ file bytes |

## Windows converter

Build on Windows with Rust:

```powershell
cargo build --release -p kx-tool
.\target\release\kx-tool.exe convert-pe .\program.exe .\program.kxex
.\target\release\kx-tool.exe inspect-kxex .\program.kxex
```

The GitHub Actions workflow also builds a Windows x64 `kx-tool.exe` artifact.

## Compatibility status

The first converter validates x86_64 PE32+ headers and wraps the original PE bytes in a KXEX container. It does **not** translate x86-64 machine code, rewrite Windows imports, or convert Win32/Win64 API calls. KolibriX still needs a PE/KXEX loader, memory mapping, relocations, import resolution, process isolation, and a Windows-API compatibility layer before packaged Windows programs can run. A KXEX file is not currently a standalone native KolibriX executable.
