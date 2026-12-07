import http from "node:http";
const PORT=process.env.PORT||3000;
const KEY=process.env.CURSEFORGE_API_KEY;
const ORIGINS=(process.env.CORS_ORIGINS||"*").split(",").map(x=>x.trim());
const send=(res,status,data)=>{res.writeHead(status,{"content-type":"application/json; charset=utf-8","access-control-allow-origin":"*","access-control-allow-methods":"GET,OPTIONS","access-control-allow-headers":"content-type","cache-control":"no-store"});res.end(JSON.stringify(data));};
async function cf(path){if(!KEY)throw Object.assign(new Error("CurseForge API key is not configured on the Nexora server."),{status:503});const r=await fetch("https://api.curseforge.com/v1"+path,{headers:{"x-api-key":KEY,"user-agent":"NexoraLauncher/0.3"}});const body=await r.json().catch(()=>({}));if(!r.ok)throw Object.assign(new Error(body?.error||body?.message||"CurseForge API request failed"),{status:r.status});return body;}
const server=http.createServer(async(req,res)=>{if(req.method==="OPTIONS"){res.writeHead(204,{"access-control-allow-origin":"*","access-control-allow-methods":"GET,OPTIONS","access-control-allow-headers":"content-type"});return res.end();}
const u=new URL(req.url,"http://localhost");
try{
 if(u.pathname==="/health")return send(res,200,{ok:true,service:"nexora-curseforge-api",keyConfigured:Boolean(KEY)});
 if(u.pathname==="/api/curseforge/search"&&req.method==="GET"){const q=(u.searchParams.get("q")||"").slice(0,100);if(!q.trim())return send(res,400,{error:"Search query is required"});const p=new URLSearchParams({gameId:"432",classId:"4471",searchFilter:q,pageSize:"12",sortField:"2",sortOrder:"desc"});const data=await cf("/mods/search?"+p);return send(res,200,{data:(data.data||[]).map(x=>({id:x.id,name:x.name,slug:x.slug,summary:x.summary,downloads:x.downloadCount,logo:x.logo?.url,websiteUrl:x.links?.websiteUrl,latestFiles:(x.latestFiles||[]).slice(0,5).map(f=>({id:f.id,displayName:f.displayName,fileName:f.fileName,gameVersions:f.gameVersions}))}))});}
 const match=u.pathname.match(/^\/api\/curseforge\/mods\/(\d+)\/files\/(\d+)$/);if(match&&req.method==="GET"){const data=await cf("/mods/"+match[1]+"/files/"+match[2]);return send(res,200,{data:data.data});}
 return send(res,404,{error:"Not found"});
}catch(e){return send(res,e.status||502,{error:e.message||"Upstream request failed"});}
});
server.listen(PORT,"0.0.0.0",()=>console.log("Nexora CurseForge API listening on "+PORT));