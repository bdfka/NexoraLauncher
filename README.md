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
