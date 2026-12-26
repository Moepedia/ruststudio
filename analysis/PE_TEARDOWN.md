# PE Teardown — Roblox Studio 0.751.0.7511605

All analysis is from direct PE header/section/import/resource parsing of the extracted files (`pe_analyze.py` / `deep_pe.py`) plus string extraction. Every binary is x86-64 (AMD64) Windows PE32+.

## Overview matrix

| Binary | Size (bytes) | Subsystem | Sections | `.text` entropy | Imported DLLs | Signed | PDB present |
| :--- | ---: | :--- | ---: | ---: | ---: | :---: | :---: |
| `RobloxStudioBeta.exe` | 247117776 | WINDOWS_GUI | 10 | 6.4864 | 57 | yes | yes |
| `RobloxCrashHandler.exe` | 12738000 | WINDOWS_GUI | 7 | 6.5917 | 29 | yes | yes |
| `StudioMCP.exe` | 10513872 | WINDOWS_CUI | 8 | 6.2328 | 14 | yes | yes |
| `QtitanBase.dll` | 1169360 | WINDOWS_GUI | 5 | 6.2822 | 11 | yes | yes |
| `QtitanDocking.dll` | 630736 | WINDOWS_GUI | 5 | 6.2499 | 12 | yes | yes |
| `QtitanOffice2016Style.dll` | 223184 | WINDOWS_GUI | 5 | 6.0855 | 11 | yes | yes |
| `datadog_profiling_ffi.dll` | 5258240 | WINDOWS_GUI | 6 | 6.3530 | 9 | no | yes |
| `dd-win-prof.dll` | 3935744 | WINDOWS_CUI | 6 | 6.4156 | 49 | no | yes |
| `NativeDialog.exe` | 20432 | WINDOWS_CUI | 5 | 5.8638 | 9 | yes | yes |

## Cross-cutting observations

- **Toolchain / build system:** MSVC C++ runtime (`MSVCP140.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`), Rich header present in every binary, PDB paths point to `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\...` (Buck2 build). `StudioMCP.exe` also contains Rust/Cargo paths (`C:\Users\Administrator\.cargo\registry\...`) and is a Rust binary (sections `.linkme_`, `.fptable`).
- **Signing:** The seven Roblox/Qtitan binaries are Authenticode-signed by `Roblox Corporation` (DigiCert Trusted G4 Code Signing RSA4096 SHA384 2021 CA1, timestamp responder SHA256 2025 CA1). Each security directory/overlay is 10,704 bytes (`WIN_CERTIFICATE` type 2). `dd-win-prof.dll` and `datadog_profiling_ffi.dll` are unsigned and have no overlay.
- **Timestamps are anomalous/randomized:** e.g. `RobloxStudioBeta.exe` raw timestamp 2674103470 = 2054-09-27; `QtitanBase.dll` = 2074-08-26; `QtitanDocking.dll` = 1977-08-10; `NativeDialog.exe` = 2099-02-08; `RobloxCrashHandler.exe` = 2070-05-30. `StudioMCP.exe` = 2026-12-09. These are not credible build dates; treat header timestamps as randomized/linker-modified. PDB GUID/age remain present (e.g. `RobloxStudioBeta.exe` GUID `b614be00f048417e6eb64cc99b791422`, age 1).
- **Packing / protection:** No evidence of a commercial packer or protector (UPX, VMProtect, Themida, Enigma, ASPack, MPRESS, Obsidium, Denuvo strings absent; no high-entropy packed `.text`). Standard MSVC section layout, Rich header, PDB path and ordinary code entropy (~6.2–6.6) indicate unpacked native binaries. Non-standard section names `ls`, `CPADinfo`, `_RDATA` occur on the Roblox binaries: `ls` (158,208 bytes) holds RVA-like 32-bit tables, `CPADinfo` begins with ASCII `daPC8`, `_RDATA` is small constant data. `.rdata` of `RobloxStudioBeta.exe` is 69.5 MB with entropy 7.19, suggesting large embedded compressed resource/data blobs rather than executable packing.
- **No delay-load imports** were found in any binary.

---

## `RobloxStudioBeta.exe`

- **Size:** 247117776 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x140000000` / `0x8b26fb8` / `0xf66c000`  
- **COFF timestamp:** raw `2674103470`; DLL characteristics `0x8160`; checksum `0xebb00ce`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\71e5e7ef8a3d2d0e\Client\RobloxStudio\Integration\StudioApp\___RobloxStudio.exe__\RobloxStudioBeta.pdb`  
- **PDB GUID / age:** `b614be00f048417e6eb64cc99b791422` / `1`  
- **Exports (4):** `AmdPowerXpressRequestHighPerformance`, `NvOptimusEnablement`, `rbxAllocate`, `rbxDeallocate`  
- **Version resource (`ID_16`):** CompanyName `Roblox Corporation`; FileDescription `RobloxStudio`; FileVersion `0, 751, 0, 7511605`; InternalName `Roblox Studio Qt`; OriginalFilename `RobloxStudioBeta.exe`; ProductName `Roblox Studio`; ProductVersion `0, 751, 0, 7511605`; LegalCopyright `Copyright © 2022 Roblox Corporation`.  
- **Resources:** 4 RT_ICON entries (651, 1,380, 2,047, 4,495 bytes), RT_GROUP_ICON 62 bytes, RT_VERSION 908 bytes, RT_MANIFEST 1,947 bytes; all language 1033.  
- **Manifest:** `requestedExecutionLevel=asInvoker`; `dpiAware=true`, `dpiAwareness=PerMonitorV2,PerMonitor`; depends on Common-Controls 6.0.0.0 (amd64); lists supportedOS GUIDs including Windows 10/11.  
- **Notable imports:** `d3d11.dll!D3D11CreateDevice`, `dxgi.dll!CreateDXGIFactory`, `WebView2Loader.dll!CreateCoreWebView2EnvironmentWithOptions`, `mimalloc.dll!mi_malloc/mi_free`, `dd-win-prof.dll!StartProfiler/StopProfiler/SetupProfiler`, `libfbxsdk.dll` (233 functions), `Qt5Widgets.dll` (2,092 functions), `Qt5Core.dll` (1,156), `Qt5Gui.dll` (733), `WINMM.dll!waveOutOpen/waveInOpen` (audio), `MFPlat.DLL` + `EVR.dll` (Media Foundation video), `WININET.dll!InternetGetConnectedState`, `WS2_32.dll` (61).  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 165352179 | `0x400` | 165352448 | 6.4864 | `0x60000020` |
| `.rodata` | `0x9db3000` | 2288 | `0x9db1800` | 2560 | 4.0036 | `0x60000020` |
| `.rdata` | `0x9db4000` | 69548600 | `0x9db2200` | 69549056 | 7.1916 | `0x40000040` |
| `.data` | `0xe008000` | 16568744 | `0xe005e00` | 5308928 | 4.9870 | `0xc0000040` |
| `.pdata` | `0xefd6000` | 5197968 | `0xe516000` | 5198336 | 7.2763 | `0x40000040` |
| `ls` | `0xf4cc000` | 157968 | `0xea0b200` | 158208 | 4.6546 | `0x40000040` |
| `CPADinfo` | `0xf4f3000` | 56 | `0xea31c00` | 512 | 0.1223 | `0xc0000040` |
| `_RDATA` | `0xf4f4000` | 560 | `0xea31e00` | 1024 | 0.3110 | `0x40000040` |
| `.rsrc` | `0xf4f5000` | 11992 | `0xea32200` | 12288 | 7.3902 | `0xc0000040` |
| `.reloc` | `0xf4f8000` | 1522620 | `0xea35200` | 1522688 | 5.4847 | `0x42000040` |

### Imports by DLL (57 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `Qt5Widgets.dll` | 2092 | `?copyAvailable@QPlainTextEdit@@QEAAX_N@Z`, `?copy@QPlainTextEdit@@QEAAXXZ`, `?ensureCursorVisible@QPlainTextEdit@@QEAAXXZ`, `?setViewportMargins@QAbstractScrollArea@@IEAAXHHHH@Z`, `?insertWidget@QBoxLayout@@QEAAXHPEAVQWidget@@HV?$QFlags@W4AlignmentFlag@Qt@@@@@Z`, `?staticMetaObject@QFrame@@2UQMetaObject@@B` |
| `Qt5Core.dll` | 1156 | `??1QRegExp@@QEAA@XZ`, `??0QRegExp@@QEAA@AEBV0@@Z`, `??0QRegExp@@QEAA@XZ`, `?toInt@QString@@QEBAHPEA_NH@Z`, `?fromUtf16@QString@@SA?AV1@PEB_SH@Z`, `?replace@QString@@QEAAAEAV1@AEBV1@0W4CaseSensitivity@Qt@@@Z` |
| `Qt5Gui.dll` | 733 | `?staticMetaObject@QGuiApplication@@2UQMetaObject@@B`, `?lastWindowClosed@QGuiApplication@@QEAAXXZ`, `?staticMetaObject@QWindow@@2UQMetaObject@@B`, `?staticMetaObject@QScreen@@2UQMetaObject@@B`, `?screenChanged@QWindow@@QEAAXPEAVQScreen@@@Z`, `?physicalDotsPerInch@QScreen@@QEBANXZ` |
| `KERNEL32.dll` | 274 | `GetFullPathNameW`, `CreateMutexExW`, `CreateSemaphoreExW`, `TerminateProcess`, `CreateProcessW`, `OpenProcess` |
| `MSVCP140.dll` | 243 | `?_Getcvt@_Locinfo@std@@QEBA?AU_Cvtvec@@XZ`, `_Mbrtowc`, `?__ExceptionPtrRethrow@@YAXPEBX@Z`, `?__ExceptionPtrToBool@@YA_NPEBX@Z`, `?__ExceptionPtrAssign@@YAXPEAXPEBX@Z`, `?__ExceptionPtrCopy@@YAXPEAXPEBX@Z` |
| `libfbxsdk.dll` | 233 | `??1FbxDataType@fbxsdk@@QEAA@XZ`, `??4?$FbxVectorTemplate3@N@fbxsdk@@QEAAAEAV01@AEBN@Z`, `??1FbxAMatrix@fbxsdk@@QEAA@XZ`, `??8?$FbxVectorTemplate3@N@fbxsdk@@QEBA_NAEBV01@@Z`, `?GetChild@FbxNode@fbxsdk@@QEBAPEBV12@H@Z`, `?SetT@FbxAMatrix@fbxsdk@@QEAAXAEBVFbxVector4@2@@Z` |
| `QtitanDocking.dll` | 124 | `?isFloat@DockWidgetPanel@Qtitan@@QEBA_NXZ`, `?caption@DockWidgetPanel@Qtitan@@QEBAAEBVQString@@XZ`, `?widget@DockWidgetPanel@Qtitan@@QEBAPEAVQWidget@@XZ`, `?activate@DockWidgetPanel@Qtitan@@QEAAXXZ`, `?staticMetaObject@DockWidgetPanel@Qtitan@@2UQMetaObject@@B`, `??1IStyleThemeHelper@Qtitan@@UEAA@XZ` |
| `USER32.dll` | 122 | `PeekMessageA`, `PostThreadMessageA`, `SetRectEmpty`, `MessageBoxA`, `AdjustWindowRectEx`, `GetWindowLongPtrA` |
| `api-ms-win-crt-math-l1-1-0.dll` | 88 | `asinf`, `tanh`, `tan`, `fmin`, `ceilf`, `lround` |
| `WS2_32.dll` | 61 | `#21`, `#23`, `#111`, `getaddrinfo`, `freeaddrinfo`, `inet_pton` |
| `ADVAPI32.dll` | 53 | `AllocateAndInitializeSid`, `RegEnumValueA`, `IsValidSid`, `GetLengthSid`, `EqualSid`, `CopySid` |
| `Qt5Network.dll` | 50 | `?isLoopback@QHostAddress@@QEBA_NXZ`, `??0QNetworkAddressEntry@@QEAA@AEBV0@@Z`, `??1QNetworkAddressEntry@@QEAA@XZ`, `?ip@QNetworkAddressEntry@@QEBA?AVQHostAddress@@XZ`, `??0QNetworkInterface@@QEAA@AEBV0@@Z`, `??1QNetworkInterface@@QEAA@XZ` |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 47 | `_setmode`, `_write`, `_get_osfhandle`, `_close`, `__stdio_common_vsprintf_p`, `__stdio_common_vswprintf_s` |
| `api-ms-win-crt-string-l1-1-0.dll` | 36 | `wcsncmp`, `wcsncpy_s`, `isgraph`, `strncat`, `toupper`, `wcscpy_s` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 35 | `_getpid`, `terminate`, `_crt_atexit`, `_Exit`, `_invalid_parameter_noinfo`, `_invalid_parameter_noinfo_noreturn` |
| `mimalloc.dll` | 24 | `mi_realloc`, `mi_free`, `mi_usable_size`, `mi_register_output`, `mi_collect`, `mi_thread_done` |
| `VCRUNTIME140.dll` | 24 | `__uncaught_exceptions`, `__C_specific_handler`, `memset`, `wcsstr`, `__std_exception_destroy`, `__current_exception_context` |
| `WINMM.dll` | 24 | `timeBeginPeriod`, `timeGetDevCaps`, `waveInReset`, `waveInAddBuffer`, `timeKillEvent`, `waveInUnprepareHeader` |
| `api-ms-win-crt-time-l1-1-0.dll` | 16 | `_ftime64_s`, `_time64`, `strftime`, `_gmtime64`, `_mktime64`, `_gmtime64_s` |
| `IPHLPAPI.DLL` | 16 | `IcmpParseReplies`, `IcmpCreateFile`, `if_nametoindex`, `IcmpSendEcho`, `IcmpCloseHandle`, `IcmpSendEcho2` |
| `QtitanOffice2016Style.dll` | 16 | `?unpolish@OfficeStyle@Qtitan@@UEAAXPEAVQWidget@@@Z`, `?unpolish@OfficeStyle@Qtitan@@UEAAXPEAVQApplication@@@Z`, `?subControlRect@Office2016Style@Qtitan@@UEBA?AVQRect@@W4ComplexControl@QStyle@@PEBVQStyleOptionComplex@@W4SubControl@5@PEBVQWidg`, `?styleHint@Office2016Style@Qtitan@@UEBAHW4StyleHint@QStyle@@PEBVQStyleOption@@PEBVQWidget@@PEAVQStyleHintReturn@@@Z`, `?standardPixmap@Office2016Style@Qtitan@@UEBA?AVQPixmap@@W4StandardPixmap@QStyle@@PEBVQStyleOption@@PEBVQWidget@@@Z`, `?standardIcon@Office2016Style@Qtitan@@UEBA?AVQIcon@@W4StandardPixmap@QStyle@@PEBVQStyleOption@@PEBVQWidget@@@Z` |
| `api-ms-win-crt-convert-l1-1-0.dll` | 15 | `strtol`, `_ecvt_s`, `strtod`, `atoi`, `strtoul`, `strtof` |
| `CRYPT32.dll` | 15 | `CryptUnprotectData`, `CryptBinaryToStringW`, `CryptStringToBinaryA`, `CryptDecodeObjectEx`, `CertOpenSystemStoreA`, `CertGetIntendedKeyUsage` |
| `QtitanBase.dll` | 15 | `?drawComplexControl@CommonStyle@Qtitan@@UEBAXW4ComplexControl@QStyle@@PEBVQStyleOptionComplex@@PEAVQPainter@@PEBVQWidget@@@Z`, `?drawControl@CommonStyle@Qtitan@@UEBAXW4ControlElement@QStyle@@PEBVQStyleOption@@PEAVQPainter@@PEBVQWidget@@@Z`, `?drawPrimitive@CommonStyle@Qtitan@@UEBAXW4PrimitiveElement@QStyle@@PEBVQStyleOption@@PEAVQPainter@@PEBVQWidget@@@Z`, `?event@CommonStyle@Qtitan@@MEAA_NPEAVQEvent@@@Z`, `?eventFilter@CommonStyle@Qtitan@@MEAA_NPEAVQObject@@PEAVQEvent@@@Z`, `?hitTestComplexControl@CommonStyle@Qtitan@@UEBA?AW4SubControl@QStyle@@W4ComplexControl@4@PEBVQStyleOptionComplex@@AEBVQPoint@@PE` |
| `Qt5Xml.dll` | 14 | `?isNull@QDomNode@@QEBA_NXZ`, `?firstChildElement@QDomNode@@QEBA?AVQDomElement@@AEBVQString@@@Z`, `?nextSiblingElement@QDomNode@@QEBA?AVQDomElement@@AEBVQString@@@Z`, `??0QDomDocument@@QEAA@AEBVQString@@@Z`, `??1QDomDocument@@QEAA@XZ`, `?documentElement@QDomDocument@@QEBA?AVQDomElement@@XZ` |
| `GDI32.dll` | 12 | `CreateDIBSection`, `GdiFlush`, `BitBlt`, `CreateCompatibleBitmap`, `GetStockObject`, `SelectObject` |
| `ole32.dll` | 12 | `StringFromGUID2`, `CLSIDFromString`, `PropVariantClear`, `CoInitializeEx`, `CoTaskMemAlloc`, `StringFromCLSID` |
| `MFPlat.DLL` | 10 | `MFCreateAttributes`, `MFCreateDXGIDeviceManager`, `MFCreateDXGISurfaceBuffer`, `MFShutdown`, `MFStartup`, `MFCreateMediaType` |
| `gdiplus.dll` | 9 | `GdipDrawLine`, `GdipSetSmoothingMode`, `GdipDeleteGraphics`, `GdipCreateFromHDC`, `GdipDeletePen`, `GdipDrawRectangle` |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | 8 | `_unlink`, `_stat64i32`, `_unlock_file`, `remove`, `_fullpath`, `_fstat64i32` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 8 | `_set_new_mode`, `realloc`, `malloc`, `free`, `calloc`, `_recalloc` |
| `dbghelp.dll` | 6 | `SymGetModuleBase64`, `SymFunctionTableAccess64`, `SymGetLineFromAddr64`, `SymFromAddr`, `SymGetSymFromAddr64`, `StackWalk64` |
| `MSACM32.dll` | 6 | `acmFormatSuggest`, `acmStreamOpen`, `acmStreamUnprepareHeader`, `acmStreamConvert`, `acmStreamPrepareHeader`, `acmStreamSize` |
| `OLEAUT32.dll` | 6 | `#7`, `#2`, `#6`, `#417`, `#9`, `#8` |
| `SHELL32.dll` | 6 | `SHGetFolderPathAndSubDirW`, `SHCreateItemFromParsingName`, `ShellExecuteW`, `CommandLineToArgvW`, `SHAppBarMessage`, `SHGetKnownFolderPath` |
| `api-ms-win-crt-utility-l1-1-0.dll` | 4 | `qsort`, `rand`, `srand`, `bsearch` |
| `COMCTL32.dll` | 4 | `#411`, `#412`, `#413`, `#410` |
| `api-ms-win-core-winrt-l1-1-0.dll` | 3 | `RoUninitialize`, `RoActivateInstance`, `RoInitialize` |
| `api-ms-win-crt-environment-l1-1-0.dll` | 3 | `getenv_s`, `getenv`, `_dupenv_s` |
| `api-ms-win-crt-locale-l1-1-0.dll` | 3 | `_configthreadlocale`, `___lc_codepage_func`, `localeconv` |
| `bcrypt.dll` | 3 | `BCryptGenRandom`, `BCryptCloseAlgorithmProvider`, `BCryptOpenAlgorithmProvider` |
| `dd-win-prof.dll` | 3 | `StartProfiler`, `StopProfiler`, `SetupProfiler` |
| `SETUPAPI.dll` | 3 | `CM_Get_Parent`, `CM_Locate_DevNodeA`, `CM_Get_Device_IDA` |
| `SHLWAPI.dll` | 3 | `PathFindFileNameW`, `PathFindExtensionW`, `AssocQueryStringW` |
| `VERSION.dll` | 3 | `GetFileVersionInfoSizeExW`, `VerQueryValueW`, `GetFileVersionInfoExW` |
| `WebView2Loader.dll` | 3 | `CreateCoreWebView2EnvironmentWithOptions`, `CompareBrowserVersions`, `GetAvailableCoreWebView2BrowserVersionString` |
| `api-ms-win-core-synch-l1-2-0.dll` | 2 | `WaitOnAddress`, `WakeByAddressSingle` |
| `dwmapi.dll` | 2 | `DwmSetWindowAttribute`, `DwmExtendFrameIntoClientArea` |
| `msdmo.dll` | 2 | `MoFreeMediaType`, `MoInitMediaType` |
| `MSWSOCK.dll` | 2 | `AcceptEx`, `GetAcceptExSockaddrs` |
| `api-ms-win-core-winrt-string-l1-1-0.dll` | 1 | `WindowsCreateStringReference` |
| `d3d11.dll` | 1 | `D3D11CreateDevice` |
| `dxgi.dll` | 1 | `CreateDXGIFactory` |
| `EVR.dll` | 1 | `MFCreateVideoSampleFromSurface` |
| `POWRPROF.dll` | 1 | `CallNtPowerInformation` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |
| `WININET.dll` | 1 | `InternetGetConnectedState` |

**Dependency interpretation for main exe:** Qt 5 desktop shell + QtitanRibbon/Docking; WebView2 (Edge Chromium) replaces an embedded CEF DLL (no CEF/Chromium DLLs shipped; only `WebView2Loader.dll` is imported and Chromium/WebView strings refer to Microsoft Edge WebView2); graphics via D3D11/DXGI imports plus runtime-loaded `vulkan-1.dll`, `d3d9.dll`, `rd3d12.dll` and OpenGL strings; physics includes Bullet (`bulletDispatcher`, `BulletContactBreak…` flags) and Roblox in-house solver/CSG; audio via FMOD (license file + `[FLog::FMOD]` strings) and Windows multimedia imports; asset import via Autodesk FBX SDK (`libfbxsdk.dll`); scripting via statically linked Luau (no separate Lua DLL); crypto/network libraries OpenSSL 3.5.0, libcurl symbols, zstd, zlib 1.2.11 are statically linked rather than separate DLLs; memory via mimalloc; telemetry via Datadog `dd-win-prof.dll` and Crashpad/Sentry/Backtrace in crash handler.

---

## `RobloxCrashHandler.exe`

- **Size:** 12738000 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x140000000` / `0x5d6c98` / `0xfea000`  
- **COFF timestamp:** raw `3168680416`; DLL characteristics `0x8160`; checksum `0xc2e3b6`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\24ba237293150fa1\Client\RobloxStudio\Platform\StudioCrashHandler\RobloxCrashHandler\___loader.exe__\RobloxCrashHandler.pdb`  
- **PDB GUID / age:** `41dfb87293b954fc87048e31d9cceaed` / `1`  
- **Exports (2):** `rbxAllocate`, `rbxDeallocate`  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 9352922 | `0x400` | 9353216 | 6.5917 | `0x60000020` |
| `.rdata` | `0x8ed000` | 2649062 | `0x8ebc00` | 2649088 | 5.8482 | `0x40000040` |
| `.data` | `0xb74000` | 4170016 | `0xb72800` | 229888 | 3.8261 | `0xc0000040` |
| `.pdata` | `0xf6f000` | 396648 | `0xbaaa00` | 396800 | 6.4976 | `0x40000040` |
| `ls` | `0xfd0000` | 8360 | `0xc0b800` | 8704 | 3.9433 | `0x40000040` |
| `CPADinfo` | `0xfd3000` | 56 | `0xc0da00` | 512 | 0.1223 | `0xc0000040` |
| `.reloc` | `0xfd4000` | 87560 | `0xc0dc00` | 88064 | 5.4490 | `0x42000040` |

### Imports by DLL (29 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `KERNEL32.dll` | 195 | `GlobalMemoryStatusEx`, `Process32Next`, `Process32First`, `CreateToolhelp32Snapshot`, `K32GetProcessImageFileNameA`, `GetModuleHandleExW` |
| `MSVCP140.dll` | 136 | `?uncaught_exception@std@@YA_NXZ`, `??_D?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ`, `?overflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHH@Z`, `?_Xbad_alloc@std@@YAXXZ`, `?_Xinvalid_argument@std@@YAXPEBD@Z`, `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@K@Z` |
| `WS2_32.dll` | 47 | `WSAIoctl`, `#151`, `#18`, `#2`, `#13`, `#10` |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 41 | `_setmode`, `_read`, `_close`, `fflush`, `_wfopen`, `fgets` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 30 | `_Exit`, `set_terminate`, `_invalid_parameter_noinfo_noreturn`, `_errno`, `signal`, `_crt_atexit` |
| `ADVAPI32.dll` | 29 | `SystemFunction036`, `CryptDestroyHash`, `CryptHashData`, `CryptCreateHash`, `CryptGetHashParam`, `CryptDestroyKey` |
| `api-ms-win-crt-string-l1-1-0.dll` | 26 | `strcat_s`, `strcpy_s`, `_wcsicmp`, `strncmp`, `isspace`, `_stricmp` |
| `api-ms-win-crt-math-l1-1-0.dll` | 22 | `sqrtf`, `ceilf`, `_dclass`, `round`, `log10`, `pow` |
| `VCRUNTIME140.dll` | 22 | `__std_terminate`, `__std_exception_copy`, `__std_exception_destroy`, `_CxxThrowException`, `memchr`, `memcmp` |
| `mimalloc.dll` | 19 | `mi_is_in_heap_region`, `mi_heap_get_default`, `mi_malloc_usable_size`, `mi_malloc`, `mi_realloc`, `mi_free` |
| `USER32.dll` | 15 | `GetProcessWindowStation`, `GetUserObjectInformationW`, `GetMessageW`, `TranslateMessage`, `DispatchMessageW`, `PostMessageW` |
| `WINHTTP.dll` | 13 | `WinHttpOpen`, `WinHttpCloseHandle`, `WinHttpConnect`, `WinHttpReadData`, `WinHttpWriteData`, `WinHttpSetOption` |
| `api-ms-win-crt-convert-l1-1-0.dll` | 12 | `strtoul`, `atoi`, `strtol`, `atoll`, `strtof`, `atof` |
| `CRYPT32.dll` | 11 | `CertCloseStore`, `CertEnumCertificatesInStore`, `CertFreeCertificateContext`, `CertGetEnhancedKeyUsage`, `CertGetIntendedKeyUsage`, `CertOpenSystemStoreA` |
| `api-ms-win-crt-time-l1-1-0.dll` | 8 | `_time64`, `_difftime64`, `_mktime64`, `_localtime64`, `_gmtime64`, `_gmtime64_s` |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | 7 | `_fullpath`, `_unlink`, `_wstat64`, `remove`, `_lock_file`, `_unlock_file` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 7 | `calloc`, `malloc`, `_set_new_mode`, `_aligned_malloc`, `realloc`, `free` |
| `ole32.dll` | 6 | `StringFromGUID2`, `CoCreateInstance`, `CoInitializeEx`, `CoUninitialize`, `CoCreateGuid`, `CoTaskMemFree` |
| `WINMM.dll` | 5 | `timeGetTime`, `timeBeginPeriod`, `timeEndPeriod`, `timeSetEvent`, `timeGetDevCaps` |
| `VERSION.dll` | 3 | `GetFileVersionInfoSizeW`, `VerQueryValueW`, `GetFileVersionInfoW` |
| `api-ms-win-core-synch-l1-2-0.dll` | 2 | `WakeByAddressSingle`, `WaitOnAddress` |
| `api-ms-win-crt-locale-l1-1-0.dll` | 2 | `localeconv`, `_configthreadlocale` |
| `api-ms-win-crt-utility-l1-1-0.dll` | 2 | `qsort`, `rand` |
| `IPHLPAPI.DLL` | 2 | `GetAdaptersAddresses`, `if_nametoindex` |
| `api-ms-win-crt-environment-l1-1-0.dll` | 1 | `getenv` |
| `dbghelp.dll` | 1 | `SymFromAddr` |
| `POWRPROF.dll` | 1 | `CallNtPowerInformation` |
| `SHELL32.dll` | 1 | `SHGetFolderPathAndSubDirW` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |

**Dependency interpretation:** Crashpad-based out-of-process crash handler (strings: `StudioCrashpadHandler`, `crashpad::CrashReportExceptionHandler`, `--sentry-upload-via-crashpad`, `--sentryUrl`, `BacktraceReporter`, `libmp` link, `https://uploads.backtrace.rbx.com/post`, `https://client-telemetry.roblox.com`, `https://ecsv2.roblox.com/client/pbe`).

---

## `StudioMCP.exe`

- **Size:** 10513872 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_CUI (code 3)  
- **Image base / entry point / image size:** `0x140000000` / `0x768bec` / `0xa0a000`  
- **COFF timestamp:** raw `1796837164`; DLL characteristics `0x8160`; checksum `0xa11085`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `StudioMCP.pdb`  
- **PDB GUID / age:** `0dbc92fe59ae284eb313318636682175` / `1`  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 8064064 | `0x400` | 8064512 | 6.2328 | `0x60000020` |
| `.rdata` | `0x7b2000` | 2084818 | `0x7b1200` | 2084864 | 5.9524 | `0x40000040` |
| `.data` | `0x9af000` | 16236 | `0x9ae200` | 11776 | 1.8058 | `0xc0000040` |
| `.pdata` | `0x9b3000` | 313212 | `0x9b1000` | 313344 | 6.5412 | `0x40000040` |
| `.linkme_` | `0xa00000` | 840 | `0x9fd800` | 1024 | 2.2915 | `0x40000040` |
| `.linkm2_` | `0xa01000` | 24 | `0x9fdc00` | 512 | 0.0204 | `0x40000040` |
| `.fptable` | `0xa02000` | 256 | `0x9fde00` | 512 | 0.0000 | `0xc0000040` |
| `.reloc` | `0xa03000` | 25472 | `0x9fe000` | 25600 | 5.4659 | `0x42000040` |

### Imports by DLL (14 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `kernel32.dll` | 95 | `WriteFile`, `CancelIoEx`, `GetSystemInfo`, `WaitForSingleObjectEx`, `GetNativeSystemInfo`, `LoadLibraryA` |
| `KERNEL32.dll` | 27 | `VirtualProtect`, `InitializeCriticalSectionEx`, `SetEnvironmentVariableW`, `FreeEnvironmentStringsW`, `GetEnvironmentStringsW`, `GetCommandLineA` |
| `ws2_32.dll` | 20 | `send`, `recv`, `accept`, `getaddrinfo`, `shutdown`, `WSAStartup` |
| `crypt32.dll` | 10 | `CertSetCertificateContextProperty`, `CertOpenStore`, `CertFreeCertificateChainEngine`, `CertFreeCertificateChain`, `CertCreateCertificateChainEngine`, `CertFreeCertificateContext` |
| `ntdll.dll` | 6 | `NtCancelIoFileEx`, `NtDeviceIoControlFile`, `NtCreateFile`, `NtWriteFile`, `NtReadFile`, `RtlNtStatusToDosError` |
| `advapi32.dll` | 3 | `RegOpenKeyExW`, `RegQueryValueExW`, `RegCloseKey` |
| `api-ms-win-core-synch-l1-2-0.dll` | 3 | `WaitOnAddress`, `WakeByAddressAll`, `WakeByAddressSingle` |
| `PSAPI.DLL` | 3 | `EnumProcessModules`, `GetModuleInformation`, `GetModuleFileNameExW` |
| `ADVAPI32.dll` | 1 | `SystemFunction036` |
| `bcrypt.dll` | 1 | `BCryptGenRandom` |
| `bcryptprimitives.dll` | 1 | `ProcessPrng` |
| `combase.dll` | 1 | `CoTaskMemFree` |
| `shell32.dll` | 1 | `SHGetKnownFolderPath` |
| `user32.dll` | 1 | `GetSystemMetrics` |

**Dependency interpretation:** Rust implementation of an MCP (Model Context Protocol) stdio-to-WebSocket proxy for Studio. Evidence: `rmcp-3.4.0` registry paths, `MCP proxy for Roblox Studio`, `Starting MCP server on stdio`, `ws://127.0.0.1:`, `axum`/`tungstenite`/`tokio` strings, `mcp.bat` launcher, `print-flags`, `--verbose`, `--stdio`. Imports only Win32 networking/crypto/process APIs (`ws2_32`, `bcrypt`, `crypt32`, `psapi`, `ntdll`).

---

## `QtitanBase.dll`

- **Size:** 1169360 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x180000000` / `0x4b954` / `0x11d000`  
- **COFF timestamp:** raw `3302478905`; DLL characteristics `0x160`; checksum `0x120cc4`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\24ba237293150fa1\Client\ThirdParty\Qtitan\__base__\QtitanBase.pdb`  
- **PDB GUID / age:** `b9fa23af293a50f5a43018d154adc68e` / `1`  
- **Exports (876):** `??0AbstractScrollWidgetBar@Qtitan@@QEAA@PEAVQWidget@@W4Orientation@Qt@@@Z`, `??0AutoHideWindowStyleOption@Qtitan@@IEAA@H@Z`, `??0AutoHideWindowStyleOption@Qtitan@@QEAA@AEBV01@@Z`, `??0AutoHideWindowStyleOption@Qtitan@@QEAA@XZ`, `??0BackstageButtonStyleOption@Qtitan@@QEAA@AEBV01@@Z`, `??0BackstageButtonStyleOption@Qtitan@@QEAA@XZ`, `??0BackstageWidget@Qtitan@@QEAA@PEAVQWidget@@PEAVQObject@@@Z`, `??0BackstageWidgetBase@Qtitan@@QEAA@PEAVQWidget@@PEAVQObject@@@Z`, `??0BaseEventArgs@Qtitan@@QEAA@XZ`, `??0CaptionButtonStyleOption@Qtitan@@QEAA@AEBV01@@Z`, `??0CaptionButtonStyleOption@Qtitan@@QEAA@XZ`, `??0ColorButton@Qtitan@@QEAA@PEAVQWidget@@@Z` …  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 321683 | `0x400` | 322048 | 6.2822 | `0x60000020` |
| `.rdata` | `0x50000` | 794144 | `0x4ee00` | 794624 | 7.4207 | `0x40000040` |
| `.data` | `0x112000` | 24536 | `0x110e00` | 22528 | 3.0633 | `0xc0000040` |
| `.pdata` | `0x118000` | 14460 | `0x116600` | 14848 | 5.5086 | `0x40000040` |
| `.reloc` | `0x11c000` | 3348 | `0x11a000` | 3584 | 5.3524 | `0x42000040` |

### Imports by DLL (11 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `Qt5Widgets.dll` | 448 | `?contextMenuEvent@QWidget@@MEAAXPEAVQContextMenuEvent@@@Z`, `?devType@QWidget@@UEBAHXZ`, `?dragEnterEvent@QGraphicsScene@@MEAAXPEAVQGraphicsSceneDragDropEvent@@@Z`, `?dragEnterEvent@QWidget@@MEAAXPEAVQDragEnterEvent@@@Z`, `?dragLeaveEvent@QGraphicsScene@@MEAAXPEAVQGraphicsSceneDragDropEvent@@@Z`, `?dragLeaveEvent@QWidget@@MEAAXPEAVQDragLeaveEvent@@@Z` |
| `Qt5Gui.dll` | 373 | `??8QColor@@QEBA_NAEBV0@@Z`, `??0QImage@@QEAA@XZ`, `??4QImage@@QEAAAEAV0@AEBV0@@Z`, `??0QBrush@@QEAA@AEBVQColor@@W4BrushStyle@Qt@@@Z`, `??1QBrush@@QEAA@XZ`, `?color@QBrush@@QEBAAEBVQColor@@XZ` |
| `Qt5Core.dll` | 334 | `?width@QRect@@QEBAHXZ`, `?height@QRect@@QEBAHXZ`, `?setWidth@QRect@@QEAAXH@Z`, `?setHeight@QRect@@QEAAXH@Z`, `?contains@QRect@@QEBA_NAEBVQPoint@@_N@Z`, `?intersected@QRect@@QEBA?AV1@AEBV1@@Z` |
| `USER32.dll` | 58 | `SetWindowLongA`, `GetWindowLongA`, `SetRect`, `GetDCEx`, `SetMenuItemInfoA`, `TrackPopupMenuEx` |
| `KERNEL32.dll` | 28 | `InitializeSListHead`, `DisableThreadLibraryCalls`, `GetSystemTimeAsFileTime`, `GetCurrentThreadId`, `GetCurrentProcessId`, `QueryPerformanceCounter` |
| `GDI32.dll` | 15 | `SetBkColor`, `GetObjectA`, `GetStockObject`, `BitBlt`, `GdiFlush`, `ExtTextOutW` |
| `VCRUNTIME140.dll` | 13 | `__std_terminate`, `__std_type_info_destroy_list`, `_purecall`, `_CxxThrowException`, `memcpy`, `memset` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 11 | `_initialize_onexit_table`, `_register_onexit_function`, `_execute_onexit_table`, `_crt_atexit`, `_cexit`, `terminate` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 3 | `_callnewh`, `malloc`, `free` |
| `api-ms-win-crt-string-l1-1-0.dll` | 1 | `strcmp` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |

**Dependency interpretation:** Component of Developer Machines Qtitan UI suite built on Qt5; imports only Qt5 + MSVC CRT + Win32/GDI. No original Qt DLLs are in this zip.

---

## `QtitanDocking.dll`

- **Size:** 630736 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x180000000` / `0x506ac` / `0x9a000`  
- **COFF timestamp:** raw `240079712`; DLL characteristics `0x160`; checksum `0x9e4a2`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\24ba237293150fa1\Client\ThirdParty\Qtitan\__docking__\QtitanDocking.pdb`  
- **PDB GUID / age:** `52f3e5d5bcedc62d7c13e485c277be0e` / `1`  
- **Exports (500):** `??0DockBarBase@Qtitan@@IEAA@AEAVDockBarBasePrivate@1@PEAVQWidget@@V?$QFlags@W4WindowType@Qt@@@@@Z`, `??0DockBarBase@Qtitan@@QEAA@PEAVQWidget@@V?$QFlags@W4WindowType@Qt@@@@@Z`, `??0DockBarManager@Qtitan@@QEAA@PEAVQWidget@@@Z`, `??0DockDocumentPanel@Qtitan@@IEAA@AEAVDockDocumentPanelPrivate@1@@Z`, `??0DockDocumentPanel@Qtitan@@QEAA@PEAVDockPanelManager@1@@Z`, `??0DockLayoutPanel@Qtitan@@IEAA@AEAVDockLayoutPanelPrivate@1@@Z`, `??0DockMainWindow@Qtitan@@QEAA@PEAVQWidget@@V?$QFlags@W4WindowType@Qt@@@@@Z`, `??0DockMainWindowLayout@Qtitan@@QEAA@PEAVQWidget@@@Z`, `??0DockManagerUpdater@Qtitan@@QEAA@PEAVDockPanelManager@1@@Z`, `??0DockPanelBase@Qtitan@@IEAA@AEAVDockPanelBasePrivate@1@PEAVQWidget@@@Z`, `??0DockPanelManager@Qtitan@@QEAA@PEAVQMainWindow@@@Z`, `??0DockPanelManager@Qtitan@@QEAA@PEAVQWidget@@PEAVQMainWindow@@@Z` …  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 342928 | `0x400` | 343040 | 6.2499 | `0x60000020` |
| `.rdata` | `0x55000` | 222064 | `0x54000` | 222208 | 5.8533 | `0x40000040` |
| `.data` | `0x8c000` | 31736 | `0x8a400` | 30208 | 3.2556 | `0xc0000040` |
| `.pdata` | `0x94000` | 16212 | `0x91a00` | 16384 | 5.6749 | `0x40000040` |
| `.reloc` | `0x98000` | 7088 | `0x95a00` | 7168 | 5.4367 | `0x42000040` |

### Imports by DLL (12 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `Qt5Widgets.dll` | 490 | `?hideEvent@QWidget@@MEAAXPEAVQHideEvent@@@Z`, `?initPainter@QWidget@@MEBAXPEAVQPainter@@@Z`, `?inputMethodEvent@QWidget@@MEAAXPEAVQInputMethodEvent@@@Z`, `?inputMethodQuery@QWidget@@UEBA?AVQVariant@@W4InputMethodQuery@Qt@@@Z`, `?keyPressEvent@QWidget@@MEAAXPEAVQKeyEvent@@@Z`, `?keyReleaseEvent@QWidget@@MEAAXPEAVQKeyEvent@@@Z` |
| `Qt5Core.dll` | 281 | `?fatal@QMessageLogger@@QEBAXPEBDZZ`, `?warning@QMessageLogger@@QEBA?AVQDebug@@XZ`, `?allocate@QArrayData@@SAPEAU1@_K00V?$QFlags@W4AllocationOption@QArrayData@@@@@Z`, `?deallocate@QArrayData@@SAXPEAU1@_K1@Z`, `?sharedNull@QArrayData@@SAPEAU1@XZ`, `??0QChar@@QEAA@UQLatin1Char@@@Z` |
| `QtitanBase.dll` | 178 | `?qtn_DPIScaledF@Qtitan@@YA?AVQPointF@@AEBV2@PEBVQWidget@@@Z`, `??0DockMarkerStyleOption@Qtitan@@QEAA@XZ`, `??1DockMarkerStyleOption@Qtitan@@QEAA@XZ`, `??0DockPhantomStyleOption@Qtitan@@QEAA@XZ`, `??1DockPhantomStyleOption@Qtitan@@QEAA@XZ`, `?dpiScaled@CommonStylePrivate@Qtitan@@SAHHPEBVQWidget@@@Z` |
| `Qt5Gui.dll` | 163 | `?actualSize@QIcon@@QEBA?AVQSize@@AEBV2@W4Mode@1@W4State@1@@Z`, `?isNull@QIcon@@QEBA_NXZ`, `?addPixmap@QIcon@@QEAAXAEBVQPixmap@@W4Mode@1@W4State@1@@Z`, `?brush@QPalette@@QEBAAEBVQBrush@@W4ColorGroup@1@W4ColorRole@1@@Z`, `?globalPos@QMouseEvent@@QEBA?AVQPoint@@XZ`, `?pos@QHoverEvent@@QEBA?AVQPoint@@XZ` |
| `KERNEL32.dll` | 26 | `CloseHandle`, `InitializeSListHead`, `DisableThreadLibraryCalls`, `GetSystemTimeAsFileTime`, `GetCurrentThreadId`, `GetCurrentProcessId` |
| `VCRUNTIME140.dll` | 13 | `__std_terminate`, `__std_type_info_destroy_list`, `__std_exception_destroy`, `_purecall`, `_CxxThrowException`, `memcpy` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 11 | `_seh_filter_dll`, `_initialize_onexit_table`, `_register_onexit_function`, `_execute_onexit_table`, `terminate`, `_initialize_narrow_environment` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 3 | `free`, `malloc`, `_callnewh` |
| `api-ms-win-crt-math-l1-1-0.dll` | 2 | `ceil`, `sqrt` |
| `api-ms-win-crt-utility-l1-1-0.dll` | 1 | `qsort` |
| `USER32.dll` | 1 | `SystemParametersInfoA` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |

**Dependency interpretation:** Component of Developer Machines Qtitan UI suite built on Qt5; imports only Qt5 + MSVC CRT + Win32/GDI. No original Qt DLLs are in this zip.

---

## `QtitanOffice2016Style.dll`

- **Size:** 223184 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x180000000` / `0x1b7f4` / `0x37000`  
- **COFF timestamp:** raw `1789799875`; DLL characteristics `0x160`; checksum `0x43953`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\24ba237293150fa1\Client\ThirdParty\Qtitan\Office2016Style\__office2016style__\QtitanOffice2016Style.pdb`  
- **PDB GUID / age:** `4e75b4b366fab875c8a94d7479868c55` / `1`  
- **Exports (75):** `??0IStyleThemeHelper@Qtitan@@QEAA@AEBV01@@Z`, `??0IStyleThemeHelper@Qtitan@@QEAA@XZ`, `??0Office2013Style@Qtitan@@QEAA@XZ`, `??0Office2016Style@Qtitan@@QEAA@V?$shared_ptr@VIStyleThemeHelper@Qtitan@@@std@@@Z`, `??0OfficeStyle@Qtitan@@IEAA@AEAVOfficeStylePrivate@1@@Z`, `??1IStyleThemeHelper@Qtitan@@UEAA@XZ`, `??1Office2013Style@Qtitan@@UEAA@XZ`, `??1Office2016Style@Qtitan@@UEAA@XZ`, `??1OfficeStyle@Qtitan@@UEAA@XZ`, `??4IStyleThemeHelper@Qtitan@@QEAAAEAV01@AEBV01@@Z`, `??_7IStyleThemeHelper@Qtitan@@6B@`, `??_7Office2013Style@Qtitan@@6B@` …  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 116095 | `0x400` | 116224 | 6.0855 | `0x60000020` |
| `.rdata` | `0x1e000` | 82646 | `0x1ca00` | 82944 | 5.8009 | `0x40000040` |
| `.data` | `0x33000` | 7544 | `0x30e00` | 6144 | 3.2411 | `0xc0000040` |
| `.pdata` | `0x35000` | 3960 | `0x32600` | 4096 | 5.1497 | `0x40000040` |
| `.reloc` | `0x36000` | 1784 | `0x33600` | 2048 | 5.1161 | `0x42000040` |

### Imports by DLL (11 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `QtitanBase.dll` | 196 | `??0RibbonStyleOption@Qtitan@@QEAA@AEBV01@@Z`, `??1RibbonStyleOption@Qtitan@@QEAA@XZ`, `?draw3dRectEx@StyleHelper@Qtitan@@SAXAEAVQPainter@@AEBVQRect@@AEBVQColor@@2@Z`, `?drawTriangle@StyleHelper@Qtitan@@SAXAEAVQPainter@@AEBVQPoint@@11AEBVQColor@@@Z`, `?drawGradientFill@StyleHelper@Qtitan@@SAXAEAVQPainter@@AEBVQRect@@AEBVQColor@@2_N@Z`, `?colorMakePale@StyleHelper@Qtitan@@SAIAEBIN@Z` |
| `Qt5Gui.dll` | 162 | `?scaled@QImage@@QEBA?AV1@AEBVQSize@@W4AspectRatioMode@Qt@@W4TransformationMode@4@@Z`, `??0QPixmap@@QEAA@XZ`, `??0QPixmap@@QEAA@AEBV0@@Z`, `??1QPixmap@@UEAA@XZ`, `??4QPixmap@@QEAAAEAV0@AEBV0@@Z`, `??4QPixmap@@QEAAAEAV0@$$QEAV0@@Z` |
| `Qt5Core.dll` | 109 | `?height@QSize@@QEBAHXZ`, `?transpose@QSize@@QEAAXXZ`, `??0QRect@@QEAA@XZ`, `??0QRect@@QEAA@AEBVQPoint@@0@Z`, `??0QRect@@QEAA@AEBVQPoint@@AEBVQSize@@@Z`, `??0QRect@@QEAA@HHHH@Z` |
| `Qt5Widgets.dll` | 89 | `?staticMetaObject@QWidget@@2UQMetaObject@@B`, `?staticMetaObject@QTabBar@@2UQMetaObject@@B`, `?staticMetaObject@QComboBox@@2UQMetaObject@@B`, `?staticMetaObject@QMdiArea@@2UQMetaObject@@B`, `?staticMetaObject@QDockWidget@@2UQMetaObject@@B`, `?staticMetaObject@QToolBar@@2UQMetaObject@@B` |
| `KERNEL32.dll` | 26 | `InitializeSListHead`, `DisableThreadLibraryCalls`, `GetSystemTimeAsFileTime`, `GetCurrentThreadId`, `GetCurrentProcessId`, `QueryPerformanceCounter` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 11 | `_seh_filter_dll`, `_configure_narrow_argv`, `_initialize_narrow_environment`, `_initialize_onexit_table`, `_register_onexit_function`, `_execute_onexit_table` |
| `VCRUNTIME140.dll` | 10 | `_purecall`, `__std_terminate`, `_CxxThrowException`, `__std_type_info_destroy_list`, `__current_exception`, `__current_exception_context` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 3 | `_callnewh`, `malloc`, `free` |
| `USER32.dll` | 3 | `ReleaseDC`, `GetDC`, `SystemParametersInfoA` |
| `GDI32.dll` | 1 | `GetDeviceCaps` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |

**Dependency interpretation:** Component of Developer Machines Qtitan UI suite built on Qt5; imports only Qt5 + MSVC CRT + Win32/GDI. No original Qt DLLs are in this zip.

---

## `datadog_profiling_ffi.dll`

- **Size:** 5258240 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_GUI (code 2)  
- **Image base / entry point / image size:** `0x180000000` / `0x32e86c` / `0x50b000`  
- **COFF timestamp:** raw `1750063987`; DLL characteristics `0x160`; checksum `0x0`  
- **Rich header:** True; **Overlay size:** 0 bytes  
- **Signature:** unsigned  
- **PDB path:** `datadog_profiling_ffi.pdb`  
- **PDB GUID / age:** `ec277fab422a4b4fbaceb01e84f6abc1` / `1`  
- **Exports (199):** `ddog_ArrayQueue_capacity`, `ddog_ArrayQueue_drop`, `ddog_ArrayQueue_force_push`, `ddog_ArrayQueue_is_empty`, `ddog_ArrayQueue_is_full`, `ddog_ArrayQueue_len`, `ddog_ArrayQueue_new`, `ddog_ArrayQueue_pop`, `ddog_ArrayQueue_push`, `ddog_CancellationToken_cancel`, `ddog_CancellationToken_clone`, `ddog_CancellationToken_drop` …  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 3509344 | `0x400` | 3509760 | 6.3530 | `0x60000020` |
| `.rdata` | `0x35a000` | 1543770 | `0x359200` | 1544192 | 5.8677 | `0x40000040` |
| `.data` | `0x4d3000` | 17120 | `0x4d2200` | 3584 | 1.9433 | `0xc0000040` |
| `.pdata` | `0x4d8000` | 168840 | `0x4d3000` | 168960 | 6.5148 | `0x40000040` |
| `_RDATA` | `0x502000` | 244 | `0x4fc400` | 512 | 2.5247 | `0x40000040` |
| `.reloc` | `0x503000` | 29976 | `0x4fc600` | 30208 | 5.4558 | `0x42000040` |

### Imports by DLL (9 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `kernel32.dll` | 122 | `GetSystemInfo`, `GetNativeSystemInfo`, `GetEnvironmentStringsW`, `FreeEnvironmentStringsW`, `GetCommandLineW`, `GetLastError` |
| `ws2_32.dll` | 20 | `send`, `bind`, `WSASend`, `shutdown`, `sendto`, `WSACleanup` |
| `crypt32.dll` | 7 | `CertEnumCertificatesInStore`, `CertCloseStore`, `CertFreeCertificateContext`, `CertVerifyTimeValidity`, `CertGetEnhancedKeyUsage`, `CertDuplicateCertificateContext` |
| `ntdll.dll` | 6 | `RtlNtStatusToDosError`, `NtCancelIoFileEx`, `NtDeviceIoControlFile`, `NtCreateFile`, `NtWriteFile`, `NtReadFile` |
| `advapi32.dll` | 3 | `SystemFunction036`, `RegQueryValueExW`, `RegOpenKeyExW` |
| `api-ms-win-core-synch-l1-2-0.dll` | 3 | `WaitOnAddress`, `WakeByAddressAll`, `WakeByAddressSingle` |
| `bcrypt.dll` | 1 | `BCryptGenRandom` |
| `bcryptprimitives.dll` | 1 | `ProcessPrng` |
| `user32.dll` | 1 | `GetSystemMetrics` |

**Dependency interpretation:** Rust/C FFI library exporting 199 `ddog_*` symbols for Datadog profiling; unsigned; PDB name `datadog_profiling_ffi.pdb`.

---

## `dd-win-prof.dll`

- **Size:** 3935744 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_CUI (code 3)  
- **Image base / entry point / image size:** `0x180000000` / `0x241924` / `0x3c5000`  
- **COFF timestamp:** raw `1777398798`; DLL characteristics `0x160`; checksum `0x0`  
- **Rich header:** True; **Overlay size:** 0 bytes  
- **Signature:** unsigned  
- **PDB path:** `C:\actions-runner\_work\datadog-dd-win-prof\datadog-dd-win-prof\build\src\dd-win-prof\Release\dd-win-prof.pdb`  
- **PDB GUID / age:** `1af621007fc47944a6afce57baedc56e` / `1`  
- **Exports (4):** `SetupProfiler`, `StartProfiler`, `StopProfiler`, `UpdateRumContext`  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 2439795 | `0x400` | 2440192 | 6.4156 | `0x60000020` |
| `.rdata` | `0x255000` | 1339186 | `0x254000` | 1339392 | 6.0169 | `0x40000040` |
| `.data` | `0x39c000` | 18168 | `0x39b000` | 15360 | 4.3135 | `0xc0000040` |
| `.pdata` | `0x3a1000` | 113052 | `0x39ec00` | 113152 | 6.4118 | `0x40000040` |
| `.rsrc` | `0x3bd000` | 1096 | `0x3ba600` | 1536 | 2.8547 | `0x40000040` |
| `.reloc` | `0x3be000` | 25032 | `0x3bac00` | 25088 | 5.4650 | `0x42000040` |

### Imports by DLL (49 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `MSVCP140.dll` | 96 | `?_Syserror_map@std@@YAPEBDH@Z`, `?_Throw_Cpp_error@std@@YAXH@Z`, `_Mtx_lock`, `_Mtx_unlock`, `_Cnd_signal`, `_Thrd_join` |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 21 | `_get_stream_buffer_pointers`, `fread`, `_fileno`, `fputc`, `fwrite`, `__acrt_iob_func` |
| `WS2_32.dll` | 19 | `#6`, `#111`, `#2`, `getaddrinfo`, `#22`, `#3` |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 16 | `terminate`, `_initterm`, `_invoke_watson`, `abort`, `_errno`, `strerror_s` |
| `VCRUNTIME140.dll` | 16 | `__std_exception_copy`, `__std_exception_destroy`, `strchr`, `_purecall`, `__std_terminate`, `memcpy` |
| `api-ms-win-core-file-l1-1-0.dll` | 13 | `WriteFile`, `CreateFileW`, `FindNextFileW`, `FindFirstFileExW`, `FindClose`, `FindFirstFileW` |
| `api-ms-win-core-processthreads-l1-1-0.dll` | 10 | `TerminateProcess`, `GetCurrentThread`, `SetThreadStackGuarantee`, `GetCurrentProcess`, `SuspendThread`, `ResumeThread` |
| `api-ms-win-crt-math-l1-1-0.dll` | 10 | `round`, `_dsign`, `_dclass`, `pow`, `_ldclass`, `_fdclass` |
| `ntdll.dll` | 9 | `RtlLookupFunctionEntry`, `RtlVirtualUnwind`, `NtCancelIoFileEx`, `RtlCaptureContext`, `NtCreateFile`, `NtWriteFile` |
| `api-ms-win-core-synch-l1-1-0.dll` | 8 | `CreateMutexA`, `ReleaseMutex`, `WaitForSingleObjectEx`, `ReleaseSRWLockShared`, `AcquireSRWLockExclusive`, `WaitForSingleObject` |
| `api-ms-win-core-synch-l1-2-0.dll` | 8 | `WakeAllConditionVariable`, `InitOnceComplete`, `InitOnceBeginInitialize`, `WakeByAddressSingle`, `WaitOnAddress`, `WakeByAddressAll` |
| `CRYPT32.dll` | 7 | `CertCloseStore`, `CertFreeCertificateContext`, `CertVerifyTimeValidity`, `CertGetEnhancedKeyUsage`, `CertDuplicateCertificateContext`, `CertEnumCertificatesInStore` |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | 6 | `_lock_file`, `_mkdir`, `remove`, `_stat64i32`, `_unlock_file`, `rename` |
| `dbghelp.dll` | 6 | `SymGetModuleInfo64`, `SymFromAddr`, `SymGetLineFromAddr64`, `SymCleanup`, `SymInitialize`, `SymSetOptions` |
| `api-ms-win-core-io-l1-1-0.dll` | 5 | `GetOverlappedResult`, `CreateIoCompletionPort`, `CancelIoEx`, `PostQueuedCompletionStatus`, `GetQueuedCompletionStatusEx` |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | 5 | `GetStdHandle`, `GetCurrentDirectoryW`, `ExpandEnvironmentStringsA`, `GetEnvironmentVariableW`, `GetEnvironmentVariableA` |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | 5 | `GetLogicalProcessorInformationEx`, `GetSystemInfo`, `GlobalMemoryStatusEx`, `GetTickCount64`, `GetSystemTimeAsFileTime` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 5 | `_callnewh`, `calloc`, `malloc`, `realloc`, `free` |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | 4 | `SetUnhandledExceptionFilter`, `GetLastError`, `UnhandledExceptionFilter`, `SetLastError` |
| `api-ms-win-core-heap-l1-1-0.dll` | 4 | `HeapReAlloc`, `GetProcessHeap`, `HeapFree`, `HeapAlloc` |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | 4 | `GetModuleHandleW`, `GetModuleHandleA`, `GetModuleFileNameA`, `GetProcAddress` |
| `api-ms-win-core-console-l1-1-0.dll` | 3 | `GetConsoleMode`, `WriteConsoleA`, `WriteConsoleW` |
| `api-ms-win-core-handle-l1-1-0.dll` | 3 | `DuplicateHandle`, `CloseHandle`, `SetHandleInformation` |
| `api-ms-win-core-localization-l1-2-0.dll` | 3 | `FormatMessageW`, `GetLocaleInfoEx`, `FormatMessageA` |
| `api-ms-win-core-processthreads-l1-1-1.dll` | 3 | `GetThreadTimes`, `IsProcessorFeaturePresent`, `GetThreadContext` |
| `api-ms-win-core-registry-l1-1-0.dll` | 3 | `RegQueryValueExA`, `RegCloseKey`, `RegOpenKeyExA` |
| `api-ms-win-crt-time-l1-1-0.dll` | 3 | `strftime`, `_localtime64_s`, `_gmtime64_s` |
| `api-ms-win-core-console-l2-1-0.dll` | 2 | `GetConsoleScreenBufferInfo`, `SetConsoleTextAttribute` |
| `api-ms-win-core-kernel32-legacy-l1-1-0.dll` | 2 | `SetFileCompletionNotificationModes`, `GetComputerNameA` |
| `api-ms-win-core-libraryloader-l1-2-1.dll` | 2 | `LoadLibraryA`, `LoadLibraryW` |
| `api-ms-win-core-memory-l1-1-0.dll` | 2 | `VirtualAlloc`, `VirtualFree` |
| `api-ms-win-core-profile-l1-1-0.dll` | 2 | `QueryPerformanceFrequency`, `QueryPerformanceCounter` |
| `api-ms-win-core-string-l1-1-0.dll` | 2 | `MultiByteToWideChar`, `WideCharToMultiByte` |
| `api-ms-win-core-sysinfo-l1-2-0.dll` | 2 | `GetSystemTimePreciseAsFileTime`, `GetNativeSystemInfo` |
| `api-ms-win-core-timezone-l1-1-0.dll` | 2 | `GetDynamicTimeZoneInformation`, `FileTimeToSystemTime` |
| `api-ms-win-crt-convert-l1-1-0.dll` | 2 | `strtol`, `strtoull` |
| `api-ms-win-crt-string-l1-1-0.dll` | 2 | `strlen`, `isdigit` |
| `api-ms-win-core-debug-l1-1-0.dll` | 1 | `IsDebuggerPresent` |
| `api-ms-win-core-file-l1-2-2.dll` | 1 | `AreFileApisANSI` |
| `api-ms-win-core-file-l2-1-0.dll` | 1 | `GetFileInformationByHandleEx` |
| `api-ms-win-core-heap-l2-1-0.dll` | 1 | `LocalFree` |
| `api-ms-win-core-interlocked-l1-1-0.dll` | 1 | `InitializeSListHead` |
| `api-ms-win-core-string-obsolete-l1-1-0.dll` | 1 | `lstrlenW` |
| `api-ms-win-crt-locale-l1-1-0.dll` | 1 | `___lc_codepage_func` |
| `api-ms-win-security-systemfunctions-l1-1-0.dll` | 1 | `SystemFunction036` |
| `bcrypt.dll` | 1 | `BCryptGenRandom` |
| `bcryptprimitives.dll` | 1 | `ProcessPrng` |
| `KERNEL32.dll` | 1 | `GetActiveProcessorCount` |
| `VCRUNTIME140_1.dll` | 1 | `__CxxFrameHandler4` |

**Dependency interpretation:** Datadog Windows native profiler core (`SetupProfiler`, `StartProfiler`, `StopProfiler`, `UpdateRumContext` exports); built from `C:\actions-runner\_work\datadog-dd-win-prof\...`; unsigned.

---

## `NativeDialog.exe`

- **Size:** 20432 bytes  
- **Architecture / subsystem:** x64 / WINDOWS_CUI (code 3)  
- **Image base / entry point / image size:** `0x140000000` / `0x1288` / `0x6000`  
- **COFF timestamp:** raw `4074219595`; DLL characteristics `0x8160`; checksum `0x14d47`  
- **Rich header:** True; **Overlay size:** 10704 bytes  
- **Signature:** Roblox Corporation, DigiCert G4 Code Signing RSA4096 SHA384 2021 CA1; cert table 10704 bytes  
- **PDB path:** `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\24ba237293150fa1\Client\RobloxStudio\Platform\NativeDialogManager\NativeDialog\___NativeDialog.exe__\NativeDialog.pdb`  
- **PDB GUID / age:** `d6ab0abef239d7d95678163979e76934` / `1`  

### Sections

| Name | Virtual address | Virtual size | Raw pointer | Raw size | Entropy | Characteristics |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `.text` | `0x1000` | 2924 | `0x400` | 3072 | 5.8638 | `0x60000020` |
| `.rdata` | `0x2000` | 3834 | `0x1000` | 4096 | 4.0806 | `0x40000040` |
| `.data` | `0x3000` | 216 | `0x2000` | 512 | 0.4647 | `0xc0000040` |
| `.pdata` | `0x4000` | 300 | `0x2200` | 512 | 2.3659 | `0x40000040` |
| `.reloc` | `0x5000` | 40 | `0x2400` | 512 | 0.5932 | `0x42000040` |

### Imports by DLL (9 DLLs)

| DLL | Function count | Sample functions |
| :--- | ---: | :--- |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 18 | `_initialize_onexit_table`, `_register_onexit_function`, `_cexit`, `terminate`, `_initialize_wide_environment`, `_configure_wide_argv` |
| `KERNEL32.dll` | 13 | `GetModuleHandleW`, `UnhandledExceptionFilter`, `IsDebuggerPresent`, `RtlVirtualUnwind`, `RtlLookupFunctionEntry`, `RtlCaptureContext` |
| `VCRUNTIME140.dll` | 4 | `__C_specific_handler`, `__current_exception`, `__current_exception_context`, `memset` |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 2 | `__p__commode`, `_set_fmode` |
| `api-ms-win-crt-heap-l1-1-0.dll` | 1 | `_set_new_mode` |
| `api-ms-win-crt-locale-l1-1-0.dll` | 1 | `_configthreadlocale` |
| `api-ms-win-crt-math-l1-1-0.dll` | 1 | `__setusermatherr` |
| `mimalloc.dll` | 1 | `mi_version` |
| `USER32.dll` | 1 | `MessageBoxW` |

