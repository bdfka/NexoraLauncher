# Nexora CurseForge API proxy

Deploy this directory as a Render Node web service.
- Build command: `npm install`
- Start command: `npm start`
- Add secret environment variable `CURSEFORGE_API_KEY` in Render (never put it in the desktop app or Git).
- Health: `/health`
- Search modpacks: `/api/curseforge/search?q=...`
- Mod files: `/api/curseforge/mods/:id/files`

CurseForge API access is subject to CurseForge's API terms and approval. The proxy intentionally does not expose the API key to clients.
