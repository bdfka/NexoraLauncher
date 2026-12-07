# NexoraLauncher
Tauri 2 + React + TypeScript desktop launcher baseline.

## Run locally
Install Node.js 20+, Rust stable and Tauri Windows prerequisites, then:
- npm install
- npm run tauri dev
- npm run tauri build

## Included
- Offline local profiles
- Java discovery from JAVA_HOME, PATH and common Windows folders
- RAM, game directory and Minecraft version settings
- Java process launch for an already-installed version directory
- Static website in website/index.html

## Important
This is an early baseline, not a finished production launcher. It does not yet download Mojang manifests, libraries, assets or native libraries. The current launch command expects an existing vanilla version folder and does not expand all modern version JSON argument placeholders. Microsoft OAuth/Xbox/Minecraft entitlement flow is not yet configured. Modloader installation is not implemented. Offline profiles do not authenticate Minecraft ownership and only work on servers permitting offline-mode.

Publish website/ as a GitHub Pages site or Render Static Site.

## Loader and modpack support (current)
- Fabric: installs through the official Fabric installer JAR.
- Forge / NeoForge: installs through their official installer JARs; enter the loader version that matches the selected Minecraft version.
- OptiFine: download the matching installer from https://optifine.net/downloads, then open the JAR from the launcher's OptiFine panel.
- CurseForge: search uses the Nexora Render proxy; import a downloaded CurseForge export ZIP to fetch available mod files and unpack overrides.

### CurseForge server configuration
Set `CURSEFORGE_API_KEY` as a secret environment variable on the Render service `nexora-curseforge-api`. Do not put this key in GitHub or the frontend. The CurseForge API proxy intentionally returns HTTP 503 until the key is configured.

The desktop UI is rendered in Tauri WebView. The browser setup wizard at `website/installer/` is a visual setup guide; the actual Windows MSI/NSIS installer is produced by the Tauri GitHub Actions workflow.
