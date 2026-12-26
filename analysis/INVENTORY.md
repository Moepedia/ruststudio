# Roblox Studio 0.751.0.7511605 — Package Inventory

- **Source zip:** `RobloxStudio.zip` (129,000,304 bytes)  
- **Source URL:** `https://setup.rbxcdn.com/version-f5b76192db064e09-RobloxStudio.zip`  
- **ZIP SHA-256:** `a0c1598f75a46f4687e4b5eb20a6168bd1942f9dcf07f9e310a3bff51f978f76`  
- **Integrity:** `unzip -t` completed successfully (no errors)  
- **Contents:** 14 files, 0 directories; 282,138,460 bytes uncompressed  
- **Version evidence:** PE `VS_VERSION_INFO` FileVersion/ProductVersion = `0, 751, 0, 7511605`; raw string `0.751.0.7511605` in `RobloxStudioBeta.exe`  

| File | Size (bytes) | Type inference | SHA-256 |
| :--- | ---: | :--- | :--- |
| `ComponentTypes.d.luau` | 41869 | Luau type-definition text | `34481b653192985d100f4a95a9a69855a208c09ab3f642d7b0a8bc6b60e0183d` |
| `NativeDialog.exe` | 20432 | PE32+ (x64 WINDOWS_CUI) | `f43183c35a7d3b2e39d31ad93a83d772b6ec99758f9bc0689c506054e611d814` |
| `QtitanBase.dll` | 1169360 | PE32+ (x64 WINDOWS_GUI) | `397f8d85b56834b3dc7a8e83196b6e7c81be8d556602c479bece0896b81975ad` |
| `QtitanDocking.dll` | 630736 | PE32+ (x64 WINDOWS_GUI) | `253c4bde2cab24d93b30d0a513fc324beea64381a6ad5039749d78e626fcf1e5` |
| `QtitanOffice2016Style.dll` | 223184 | PE32+ (x64 WINDOWS_GUI) | `f71ba384b5986fb4c4a8faf2242cf690d3397341107644feb68de75d99ce334e` |
| `ReflectionMetadata.xml` | 440869 | XML document | `5750f7f1bc6b1ea02c36fc908da6388811477144d3da33a306888cf0495ebacd` |
| `RobloxCrashHandler.exe` | 12738000 | PE32+ (x64 WINDOWS_GUI) | `c4425ee45800051bcf6936c672956dbe4d186a69444ad2f7a3ed8bc40fec24d9` |
| `RobloxStudioBeta.exe` | 247117776 | PE32+ (x64 WINDOWS_GUI) | `a3eb6e3d9e2db8c3136f3abb32df383667e0e24c433f9ec2839e24c1ab56e0e9` |
| `RobloxStudio_license.html` | 32519 | HTML license document | `f1a8d0a89b4accf8351ca796a2b7fabf26e4e85857942a3d4406647c3c699930` |
| `StartPageSystemMenu.xml` | 2044 | XML document | `f62985606db7cb702f825f4a969d099a48960c165da40c2fa038f54b0648455d` |
| `StudioMCP.exe` | 10513872 | PE32+ (x64 WINDOWS_CUI) | `d96be2a6a43bc24e6d779f8f227e9e718c5ef70363189c7ef9e91410068fe1ba` |
| `SystemMenu.xml` | 13815 | XML document | `ba0121465ecd02df674e9ecb2ec3dcd0c0df4eb461867f737cb24ed657e3211d` |
| `datadog_profiling_ffi.dll` | 5258240 | PE32+ (x64 WINDOWS_GUI) | `6b3ada142fa17c86e777691278555a4757c035e58246cea3e681b66ac7de6493` |
| `dd-win-prof.dll` | 3935744 | PE32+ (x64 WINDOWS_CUI) | `1e5998697cbad5d9800428bec8afd88285f7411fc05de9cb9453e776b01ee6f3` |

## Package-level notes

- The zip contains no `.rbxl`, `.rbxlx`, `.rbxm`, or `.rbxmx` fixture files; the only schema/config assets are `ReflectionMetadata.xml`, `SystemMenu.xml`, `StartPageSystemMenu.xml`, `ComponentTypes.d.luau`, and `RobloxStudio_license.html`.
- `RobloxStudioBeta.exe` imports `Qt5Core.dll`, `Qt5Gui.dll`, `Qt5Widgets.dll`, `Qt5Network.dll`, `Qt5Xml.dll`, `mimalloc.dll`, `libfbxsdk.dll`, `WebView2Loader.dll`, and MSVC runtime DLLs that are **not present in this zip**. The package as extracted is therefore not a complete standalone runtime set (they must come from another installer/package or system installation).
- Non-Microsoft runtime components present: `QtitanBase.dll`, `QtitanDocking.dll`, `QtitanOffice2016Style.dll` (Qtitan UI suite), `dd-win-prof.dll`, `datadog_profiling_ffi.dll`, `StudioMCP.exe`, `RobloxCrashHandler.exe`, `NativeDialog.exe`.
