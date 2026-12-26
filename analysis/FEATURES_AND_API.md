# Roblox Studio 0.751.0.7511605 — Features & API Evidence

Evidence base: strings extracted with `strings -n 6` from all 9 PE binaries (plus UTF-16LE strings), PE import tables, and packaged XML/Luau/HTML assets. String-file references point to `/sdcard/RustStudio/analysis/strings/`.

## 1. Identity & build metadata

- Executable: `RobloxStudioBeta.exe` (247,117,776 bytes; x64 GUI PE).
- Version: PE version resource `FileVersion` / `ProductVersion` = `0, 751, 0, 7511605`; raw string `0.751.0.7511605` (offset line 249658 of `strings -n 6` output; VS_VERSION_INFO InternalName `Roblox Studio Qt`).
- Build system: Buck2 paths in PDBs: `C:\buildAgent\work\gameenginebuck2------43\buck-out\v2\art\root\71e5e7ef8a3d2d0e\Client\RobloxStudio\Integration\StudioApp\___RobloxStudio.exe__\RobloxStudioBeta.pdb`.
- License file `RobloxStudio_license.html` headings (11): WIL, FMOD, Qt, msgpack-c, FlowLayout (code.qt.io), WebView2, FBX, Fira Mono, Noto Sans CJK, Source Sans Pro, Roblox Studio.

## 2. UI framework, panels & tools

- **Framework:** Qt 5 (`Qt5Core.dll`, `Qt5Gui.dll`, `Qt5Widgets.dll`, `Qt5Network.dll`, `Qt5Xml.dll` imports) plus Qtitan `Office2016Style` theme, `QtitanDocking` dock widgets, `QtitanBase` (exports include `Qtitan::DockBarManager`, `DockBarBase`; 500/876/75 exported C++ symbols respectively).
- **Ribbon/menu definition files:** `SystemMenu.xml` and `StartPageSystemMenu.xml` define menus File, Edit, View, Plugins, Test, Window, Help with FFlag-gated actions (e.g. `fflag="DevAssetExport"`, `fflag="StudioUnifiedPublishAction"`, `fflag="DebugStudioAllowFlagEditor"`).
- **Window-menu tools/panels (from `SystemMenu.xml` action names):** Explorer, Properties, Output, Assistant, Activity Feed, Asset Manager, Toolbox, Place Version History, Material Manager, Material Generator, Terrain Tools/Palette Editor, Texture Generator, Audio Activity Monitor, Animation Editor, Layered Clothing Editor, Avatar Previewer, Annotations, Live Collaborators, Breakpoints, Call Stack, Watch, Internal Debugger, Input Action Manager, Localization Tools, Diagnostics, Microprofiler, Network/Summary/Physics/Render Stats, Scene Analysis, Collection Debugger, Command Bar, Drafts, Find/Replace, Object Browser, Script Analysis, Script Performance, Tag Editor, Task Scheduler, Inspector, Storybook, User Input Playback, 3D Grid/Wireframe/UI visibility toggles, etc.
- **Test/Emulation tools:** Play, Play From Camera, Run, Team Test, Start Server, Device Emulator, Player Emulator, breakpoint modes, step into/out/over, client/server viewports, add clients, pause/resume/step/reset/cleanup, exit client.
- **Web/embedded UI:** Microsoft Edge WebView2 (`WebView2Loader.dll` imports `CreateCoreWebView2EnvironmentWithOptions`, `CompareBrowserVersions`; strings `StudioEmbeddedBrowserWebView2`, `Studio.Auth.AuthDialog.InvalidWebView2`, `ToolboxWebViewInitialized`, `CreatorStoreWebViewInitialized`, `ReactDevToolsWebViewInitialized`, `PublishStatusWebViewInitialized`, `CreatorConfigWebViewInitialized`). No CEF/Chromium DLL or `libcef` strings found.
- **Built-in plugin IDs found (`rplg_sabuiltin_*`):** `Ribbon`, `ExplorerPlugin`, `CreatorConfig`, `CreatorStore`, `ReactDevTools`, `Assistant`.
- **Additional bundled plugin/asset names referenced in strings:** `ActivityFeed.rbxm`, `AnimLibraryInstaller.rbxm`, `AssetAccess.rbxm`, `AssetManager.rbxm`, `Assistant.rbxm`, `AttenuationCurveEditor.rbxm`, `AudioActions.rbxm`, `AudioEqualizerEditor.rbxm`, `AvatarSettings.rbxm`, `CancellableDialog.rbxm`, `CollectionDebugger.rbxm`, `CollisionGroupsEditor.rbxm`, `ControlsEmulator.rbxm`, `Debugger.rbxm`, `Dialog.rbxm`, `DirectionalCurveEditor.rbxm`, `ErrorReporter.rbxm`, `ExplorerPlugin.rbxm`, `FindReplaceAll.rbxm`, `FlagEditor.rbxm`, `LoginPage.rbxm`, `ModerationDialog.rbxm`, `Notifications.rbxm`, `PlaceAnnotations.rbxm`, `PluginManagement.rbxm`, `PropertiesPlugin.rbxm`, `Ribbon.rbxm`, `StartPage.rbxm`, `SuperTemplate.rbxm`, `SystemMenu.rbxm`, `Tutorials.rbxm`, `UserInputPlayback.rbxm`, `UserProvidedDefaults.rbxm`, `VisualizationModes.rbxm`.

## 3. Scripting: Luau, reflection, plugins

- **Luau:** Copyright string `$Luau: Copyright (C) 2019-2024 Roblox Corporation $`; `$URL: luau.org $`; no numeric Luau semver banner found. Evidence of type solver V2 and language features: `UseNewLuauTypeSolver`, `LuauSolverV2`, `LuauTypeSolver`, `Studio-Luau-NewSolver`, `LuauExportValueSyntax`, `LuauExperimentalIfLocalSyntax`, `LuauExperimentalWhileLocalSyntax`, `DebugLuauTryCatchSyntax`, `DebugLuauUserDefinedClasses`, `Studio::LuauTypeSolverAttribute`, `LuauForgeChunks`, `luau-telemetry.*` events, `luauheap_%Y%m%d-%H%M%S.json` heap report filename.
- **Script/package file conventions (strings):** `init.luau`, `init.server.luau`, `init.client.luau`, `init.plugin.luau`, `init.local.luau`, `init.legacy.luau`, `.luau`, `.lua`, `.luaurc`; error `Script file must have a .lua or .luau extension: %s`; `ComponentTypes.d.luau` shipped at package root.
- **Parallel Luau:** `Actor` class in ReflectionMetadata; strings `task.synchronize`/`task.desynchronize` telemetry (`luau-telemetry.bad-synchronize-call`, `bad-desynchronize-call`, `task-exclusivity`), `ScriptContext`, `RBXScriptSignal`, `RBXScriptConnection` API surfaces.
- **`ComponentTypes.d.luau`:** 1,292 lines, generated by `studio-code-generator` (comment says `git rbx gen studio-components`), 68 exported types. First types: `ComponentScriptSignal`, `ActionUpdateInfo`, `AdPlacementConfig`, `AllPlacesCloseConfig`, `AssetExportSettings`, `AssetMetadata`, `AssetPublishOperationStatus`, `AssetPublishRequest`, `AssetPublishStartResult`, `AssetPublishState`, `AssetRequestAccessFailure`, `AssetSubject`, `AssetSubjectFailedShare`, `AssetVersionPublishState`, `CaptionButtonColors`, `ControlChangeResult`, `ControlValueUpdate`, `DialogButtonProperties`, `DialogInteraction`, `DialogInternalProperties`, `DialogProperties`, `DialogState`, `DialogSuppressionProperties`, `EmulatedDeviceInfo`, `InsertJobData`, `InteractionEvent`, `MenuEntry`, `MenuVisibility`, `NotApprovedRestriction`, `PlaceCloseConfig`, `PlaceLaunchInfo`, `PlaceOpenConfig`, `PlacePublishResult`, `PlaceSaveResult`, `PlaceVersionNotes`, `PlayTestConfig`, `PluginAssetConfig`, `PluginError`, `QueueItemProperties`, `QuickSignInInfo` … ending with `StudioUri`, `SystemMenuDefinition`, `TCCollaboratorsJoinInfo`, `TeamTestPlaceInfo`, `TeamTestSessionInfo`, `UserDetails`, `VisibleCustomDialog`, `VisibleDialog`, `WebBrowserWidgetConfig`, `WidgetAttachmentInfo`, `WidgetInfo`, `WidgetRegistration`.
- **Reflection metadata (`ReflectionMetadata.xml`, 440,869 bytes, XML schema URL `http://www.roblox.com/roblox.xsd` version 4):** 430 `ReflectionMetadataClass` items, 13 `ReflectionMetadataEnum`, 39 `ReflectionMetadataEnumItem`; 1,238 `ReflectionMetadataMember`, 162 `ReflectionMetadataProperties`, 41 `ReflectionMetadataFunctions`, 21 `ReflectionMetadataEvents`, 11 `ReflectionMetadataYieldFunctions`, 4 `ReflectionMetadataCallbacks`. Class categories: 3D Interfaces, Adornments, Ads, Animations, Avatar, Constraints, Effects, Environment, GUI, Input, Interaction, Legacy Body Movers, Lights, Localization, Meshes, Parts, Physics, Post Processing Effects, Scripting, Sensors, Sounds, Styling, Text Chat, Values, World. First classes include Actor, BindableFunction, BindableEvent, TouchTransmitter, ForceField, PluginManager, PluginManagerInterface, TeleportService, Plugin, PluginMouse, Glue, CollectionService, JointsService, RunService, BadgeService, LogService, AssetService, HttpService, AnalyticsService, InsertService. Enums: ContextActionResult, AlphaMode, PartType, Material, Status, SaveFilter, PrivilegeType, Genre, GearGenreSetting, GearType, SortOrder, ZIndexBehavior, ScaleType.
- **Plugin API surface (strings):** `PluginManager`, `PluginManagerInterface`, `Plugin`, `PluginMouse`, `PluginDrag`, `PluginAction`, `PluginToolbar`, `PluginToolbarButton`, `PluginMenu`, `PluginGui`, `DockWidgetPluginGui`, `PluginGuiService` references; Open Cloud plugin authoring scopes (`Studio.Permissions.Scope.*`), `PluginOrOpenCloud`, `PluginId`, `.luaurc` project config, `.rbxmx`/`.rbxm` plugin packages; `InstalledPlugins` path regex `([^/]+)/InstalledPlugins/([^/]+)/([^/]+)/Plugin\.rbxm`.
- **Open Cloud / permissions:** `OpenCloudService`, `OpenCloudApiV1`, `OpenCloudSession`, `universe.place.luau-execution-session:read/write`, and 60+ `Studio.Permissions.Scope.*` strings, including `LuauExecutionRead`, `LuauExecutionWrite`, `PlaceRead`, `PlaceWrite`, `PlacePublish`, `DataStoreRead/Update/Delete/List`, `AssetRead/Write`, `UniverseRead/Write`, `SecretRead/Write`, `MemoryStore*`, `Group*`, `User*`, `AnalyticsRead`, `ThumbnailRead/Write`.

## 4. Command-line flags & automation

Found as raw strings in `RobloxStudioBeta.exe` (and duplicated lowercase variants, likely argparse/flag registry). Verified names include:

`-runScriptFile`, `-outputFile`, `-quitAfterExecution`, `-placeId`, `-universeId`, `-pluginId`, `-assetId`, `-creatorId`, `-creatorType`, `-placeVersion`, `-server`, `-client`, `-local`, `-baseUrl`, `-channel`, `-parentPid`, `-parentSessionGuid`, `-playTestSessionGuid`, `-localPlaceFile`, `-localProjectFile`, `-numTestServerPlayersUponStartup`, `-playerEmulatorSerializedValues`, `-rbxTransportPort`, `-rbxTransportToken`, `-openScriptPath`, `-openScriptFromId`, `-startLine`, `-startCharacter`, `-endLine`, `-endCharacter`, `-targetInstanceId`, `-annotationId`, `-adPlacementId`, `-input`, `-publish`, `-hq-mesh-intermediate`.

Related log/CLI strings: `CommandLineArguments`, `__CommandLine__`, `CommandLinePermissions`, `ArgCount`, `BaseUrl loaded from command line %s`, `temporaryScript://CommandLine_`, `LanguageService.CommandLine`, `Script file must have a .lua or .luau extension: %s`.

## 5. File formats, serialization & asset protocols

- Extensions found in filters/strings: `.rbxl` (binary place), `.rbxlx` (XML place), `.rbxm` (binary model/plugin), `.rbxmx` (XML model), `.rbx`; file dialogs: `*.rbxl`, `*.rbxlx`, `*.rbxm`, `*.rbxmx`, `*.lua`, `*.luau`, `*.fbx *.obj *.gltf *.glb`; output `%1/server.rbxl`, `*_AutoRecovery_*.rbxl`, `*_AutoRecovery_*.rbxl`, `UserProvidedDefaults.rbxm`, `Place.rbxl`.
- Binary Roblox format markers: `<roblox!` (8 bytes; matched in code as literal `H¸<roblox!` / `H¹<roblox!`), plus chunk/type tokens `HEAD`, `END`, `INST`, `PROP`, `META`, `SSTR`, `OSTR`, `SIGN`, `SIGU`, `HASH`, `INTERNAL_TYPE` (strings near `<roblox!` in `.rdata`). `RbxmFileManager` strings describe RBXM chunk reading, checksum/cache files, decompression and detached signature chunk handling.
- **PlaceArchive (new archive/container path):** strings `PlaceArchiveWrite`, `PlaceArchiveRead`, `StudioLocalPlaceArchiveWrite`, `StudioCloudPlaceArchiveWrite`, `PlaceArchiveMaxContentRecordCount`, `PK\x03\x04` (literal magic string followed by `PlaceArchiveMaxContentRecordCount`), `blake3-128`, `objects/`, `manifest.jsonl`, `Place.rbxl`, and validation errors: `Archive has no manifest.jsonl`, `Archive has a member other than manifest.jsonl and its objects`, `Archive manifest exceeds its limits`, `Archive manifest header is invalid or unsupported`, `Archive embedded content collides with the root scene`. This is evidence of a zip-like place archive with JSONL manifest, blake3-128 digests, and embedded content records.
- **Asset URL schemes:** `rbxasset://` (local bundled paths, e.g. `rbxasset://models/UniversalApp/UniversalApp.rbxm`, `rbxasset://models/InExperience/InExperience.rbxm`, `rbxasset://models/DataModelPatch/DataModelPatch.rbxm`; many UI texture paths under `rbxasset://textures/ui/...`), `rbxassetid://<id>`, `rbxthumb://type=...`, `rbxhttp` references; regex for installed plugins `.../InstalledPlugins/.../Plugin.rbxm`.
- **3D import/export:** Autodesk FBX SDK (`libfbxsdk.dll`, 233 imports), glTF 2.0 (`.gltf`, `.glb`, `/Export.gltf`, `*.fbx *.obj *.gltf *.glb`), Wavefront OBJ, Draco RTTI strings (`draco::MeshPredictionScheme...` in RTTI dump) indicate Draco mesh compression support. AP4 RTTI strings (`AP4_Array`, `AP4_DataBuffer`, `AP4_SampleDescription`) indicate an MP4/ISO-BMFF parser (Bento4-style) in binary.

## 6. Network endpoints & domains

Domains extracted (41; see `strings/domains.txt`):

`apis.rbxcdn.com`, `apis.roblox.com`, `apis.simulprod.com`, `assetdelivery.roblox.com`, `assetgame.roblox.com`, `c0ak.rbxcdn.com`, `c0cfly.rbxcdn.com`, `c0hw.rbxcdn.com`, `c0ll.rbxcdn.com`, `client-telemetry.roblox.com`, `clientsettingscdn.roblox.com`, `cn.roblox.com`, `create.roblox.com`, `developer.roblox.com`, `devforum.roblox.com`, `ecsv2.roblox.com`, `en.help.roblox.com`, `fts.rbxcdn.com`, `github.rbx.com`, `logs.simulprod.com`, `play.roblox.com`, `play.sitetest1.robloxlabs.com`, `play.sitetest2.robloxlabs.com`, `play.sitetest3.robloxlabs.com`, `qdmux.roblox.com`, `sentry-relay.rbxinfra.com`, `sentry.stage.rbx.com`, `test.public.ecs.roblox.com`, `tr.rbxcdn.com`, `tracing-grpc.roblox.com`, `tracing.roblox.com`, `trs.rbxcdn.com`, `upload.crashes.rbxinfra.com`, `uploads.backtrace.rbx.com`, `wasm-stage.rbx.com`, `wasm.rbx.com`, `www.roblox.com`, `www.robloxlabs.cn`, `www.sitetest1.robloxlabs.com`, `www.sitetest2.robloxlabs.com`, `www.sitetest3.robloxlabs.com`.

Notable URLs/API paths (`strings/http_endpoints.txt`, 1,599 unique URLs/candidates):

- `https://apis.roblox.com/adaptive-config-service/public/v1/configs/perfdata/envs/production:settings`
- `https://apis.roblox.com/discovery-api/omni-recommendation`
- `https://apis.roblox.com/experience-signals-ingest/public/v1/eventsover`
- `https://apis.roblox.com/rtc-backend`
- `https://apis.rbxcdn.com/config-asset-mapping-api/v1/get-asset-id?resourceId={}&resourceType=1&repositoryType={}`
- `https://assetdelivery.roblox.com/v1/asset/?id=`
- `https://assetgame.roblox.com/asset/?id=`
- `https://ecsv2.roblox.com/client/pbe`
- `https://tracing.roblox.com/v1/traces`
- `https://uploads.backtrace.rbx.com/post`
- `https://sentry-relay.rbxinfra.com/api/15/minidump/?sentry_key=c17c3208072138b08e2d48575a4b31a7`
- `https://create.roblox.com/dashboard/creations`
- `https://devtools.react-luau.dev`
- `http://localhost:33001/filterandtranslate`
- `http://localhost:8360`
- `http://127.0.0.1:8001/submit_image_snapshot`
- `http://127.0.0.1:8080/validate`
- `ws://127.0.0.1:`

China/regional variants: `assetdelivery.roblox.qq.com`, `assetgame.roblox.qq.com`, `assetdelivery.s.robloxdev.cn`, `www.roblox.qq.com`, `www.s.robloxdev.cn`.
Sentry DSNs are embedded as `@sentry-relay.rbxinfra.com/...` and `@sentry.stage.rbx.com/...`; Crashpad/Sentry/Backtrace endpoints appear in both main exe and `RobloxCrashHandler.exe`.

## 7. Logs, crash handling & local paths

- Logs/auto-save/config strings: `cd /d %LOCALAPPDATA%\Roblox && .\{}`, `C:\Windows\Temp`, `\AppData\Local\Temp`, `/ScriptAutosaves`, `AutoSaveStarted`, `fileOpenAutoSavesAction`, `GlobalBasicSettings_13_Studio.xml`, `AnalysticsSettings.xml` (sic), `SystemMenu.xml`, `StartPageSystemMenu.xml`, `AppSettings.xml` (searched for `Settings`, `ContentFolder`, `BaseUrl`), `Features/DeveloperTools/DeviceEmulation/EmulatedDevices.xml`.
- Crash infrastructure: Google Crashpad (`CrashpadClient`, `CrashReportExceptionHandler`, `StudioCrashpadHandler.cpp`, `--sentry-upload-via-crashpad`, `--sentryUrl`, `UseCrashpad`, `\.\pipe\crashpad_%lu_`), Backtrace (`BacktraceReporter`, `https://uploads.backtrace.rbx.com/post`), Sentry relay, `upload.crashes.rbxinfra.com/post`, `tracing.roblox.com/v1/traces`, `tracing-grpc.roblox.com`.
- Registry: `Software\ROBLOX Corporation\Roblox`, `HKEY_CURRENT_USER\Software\Roblox\RobloxStudio` with value `ContentFolder` (from launcher command snippet).
- Telemetry/profiling: `dd-win-prof.dll` (Datadog), `datadog_profiling_ffi.dll`, `https://client-telemetry.roblox.com`, `https://ecsv2.roblox.com/client/pbe`, `https://tracing.roblox.com/v1/traces`, `TelemetryEventIngestUseZstdCompression`.

## 8. MCP (Model Context Protocol) component

`StudioMCP.exe` (10,513,872 bytes; Rust, console subsystem) is an MCP proxy for Studio: strings `MCP proxy for Roblox Studio`, `Starting StudioMCP v`, `Starting MCP server on stdio`, `rmcp-3.4.0` (Cargo registry paths under `C:\Users\Administrator\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f`), `tokio`, `axum`, WebSocket server binding `ws://127.0.0.1:`, `Bound port, starting WS host server`, `Allowed unauthenticated WebSocket request: mode=observe`, auth rejection mode `enforce`. CLI options from strings: `--verbose`, `--stdio`, `--print-flags` (`Print every declared fast flag with its current value, then exit`). Launcher snippets in main exe: `mcp.bat`, `StudioMCP.exe`, `StudioMCPHook.bat`, `call "%~dp0mcp.bat" %* 2>nul`, and flags `StudioMCPProxyToken*`, `StudioMCPFailCallsOnStudioDisconnect`, `StudioMCPToolCallTimeoutSeconds`. Assistant settings mention enabling the MCP server.

## 9. Graphics/audio/physics library evidence

- **Graphics string flags:** `DebugGraphicsPreferD3D11`, `DebugGraphicsPreferOpenGL`, `DebugGraphicsPreferMetal`, `DebugGraphicsPreferVulkan`, `StudioDisableOpenGLGraphicsMode`, `DebugGraphicsDisableOpenGL`, `GfxD3D11MostRecentNonOOMHRESULT`, `GfxD3D11DeviceRemovedReason`, `idxgi.dll` (DXGI), `rd3d12.dll`, `vulkan-1.dll`, `d3d9.dll`, `OpenGL`, `CreateDXGIFactory1`/`CreateDXGIFactory`, `Direct3DCreate9`. Imports `d3d11.dll!D3D11CreateDevice`, `dxgi.dll!CreateDXGIFactory`.
- **Video/media:** `MFPlat.DLL` (Media Foundation startup/attributes/buffers), `EVR.dll!MFCreateVideoSampleFromSurface`, `msdmo.dll`, `MSACM32.dll`, `WINMM.dll` waveIn/waveOut; strings for `VideoCodec`, WebRTC RTP header extensions (`http://www.webrtc.org/experiments/rtp-hdrext/...`) and VP8 temporal-layer source paths (`B:\Client\dependencies\webrtc\modules\video_coding\codecs\vp8\...`).
- **Physics:** `[FLog::Physics] Set bulletDispatcher to: %p`, `Remove bulletDispatcher`, `BulletContactBreakThresholdPercent`, `BulletContactBreakOrthogonalThresholdPercent`, `DebugRakNetCrashEarlyWhenFailedToStopUpdateLoopGracefully`; plus Roblox solver/constraint strings (`CollisionGroupGuard`, `PhysicsMeshCompression`, `ZstdCompression`).
- **Audio:** FMOD license entry and strings: `FMOD API error, FMOD_RESULT:{}`, `Shared FMOD System`, `FMOD Worker Thread`, `FMODSoundChannels`, `[FLog::Audio] FMOD initialization failed with error code {}!`, `[DFLog::SoundTrace] FMOD ...`, `FMODReportDeviceInfo`.
- **Input:** `XInput1_3.dll` / `XInput9_1_0.dll` strings, `XInputGetState`, `XInputSetState`, controller mapping strings `xinput,*:a:b0,b:b1,...`.
- **Crypto/compression:** `OpenSSL 3.5.0 8 Apr 2025`; OpenSSL module strings (`CRYPTOGAMS by <appro@openssl.org>`, `openssl-version`, `C:\actions-runner\_work\openssl\openssl\...`); zlib `deflate 1.2.11`, `inflate 1.2.11`; zstd strings (`ZSTD_compress`, `zstd compress error`, `SerializerBinaryReuseZstdDecompressContext`, `ZstdCompression`); libcurl symbols (`curl_easy_getinfo`, `curl_multi_cleanup`, `curl_share_cleanup`).
- **HTTP/telemetry:** libcurl (statically linked symbols), `WINHTTP.dll` in crash handler (13 imports), `WININET.dll!InternetGetConnectedState` in main exe; gRPC/OpenSSL source paths (`B:\Client\dependencies\grpc\src\core\...`).

## 10. Packaged schema/test-fixture inspection

- `ReflectionMetadata.xml`: parsed above; not a test fixture, it is Studio’s class/property/enum metadata schema (430 classes, 13 enums, 39 enum items).
- `SystemMenu.xml` / `StartPageSystemMenu.xml`: menu action definitions with FFlag conditions; parsed above.
- `ComponentTypes.d.luau`: Modular Studio Framework Luau generated type definitions (68 exported types, 1,292 lines); header says `This file was generated by studio-code-generator. Do not modify it... Run: git rbx gen studio-components`.
- `RobloxStudio_license.html`: third-party license notices (11 sections: WIL, FMOD, Qt, msgpack-c, FlowLayout code.qt.io, WebView2, FBX, Fira Mono, Noto Sans CJK, Source Sans Pro, Roblox Studio).
- No `.rbxlx`, `.rbxl`, `.rbxmx`, `.rbxm`, or XML test fixture files are shipped as separate files in this zip; strings reference many bundled plugin `.rbxm` names, but no uncompressed `<roblox!\x89\xff\r\n\x1a\n` payload was found embedded verbatim in `RobloxStudioBeta.exe` (payloads may be compressed/embedded or delivered via OTA). No genuine ZIP archive headers inside the exe (PK\x03\x04 hits at 0x4312e36, 0x4313dcf, 0x43158b4, 0x92f1981 are x86 `push rbx` opcodes; 0xa52f778 is the literal PlaceArchive magic string).
