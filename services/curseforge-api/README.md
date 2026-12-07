# Nexora CurseForge API proxy

Small server-side proxy for CurseForge modpack search and file metadata.
Never expose CURSEFORGE_API_KEY in the desktop app or website.

## Render
- Runtime: Node
- Root directory: services/curseforge-api
- Build command: npm install
- Start command: npm start
- Environment variable: CURSEFORGE_API_KEY (set privately in Render Dashboard)

Endpoints:
- GET /health
- GET /api/curseforge/search?q=all+the+mods
- GET /api/curseforge/mods/:modId/files/:fileId

CurseForge game ID: 432; modpack class ID: 4471.
