#![cfg_attr(not(debug_assertions),windows_subsystem="windows")]
use serde::Deserialize;use std::{path::PathBuf,process::{Command,Stdio}};
#[derive(Deserialize)]#[serde(rename_all="camelCase")]struct Config{game_dir:String,java_path:String,memory_min:u32,memory_max:u32,version:String}
#[derive(Deserialize)]struct Account{name:String,uuid:String,#[serde(rename="type")]account_type:String}
fn default_game_dir()->PathBuf{dirs::data_dir().unwrap_or_else(||PathBuf::from(".")).join(".minecraft")}
#[tauri::command]fn detect_java()->Vec<String>{let mut out=Vec::new();if let Ok(home)=std::env::var("JAVA_HOME"){let p=PathBuf::from(home).join("bin").join(if cfg!(windows){"java.exe"}else{"java"});if p.exists(){out.push(p.to_string_lossy().to_string());}}if let Ok(path)=std::env::var("PATH"){for d in std::env::split_paths(&path){let p=d.join(if cfg!(windows){"java.exe"}else{"java"});if p.exists(){let s=p.to_string_lossy().to_string();if !out.contains(&s){out.push(s);}}}}#[cfg(windows)]for d in [r"C:\Program Files\Java",r"C:\Program Files\Eclipse Adoptium",r"C:\Program Files\Microsoft"]{if let Ok(es)=std::fs::read_dir(d){for e in es.flatten(){let p=e.path().join("bin").join("java.exe");if p.exists(){out.push(p.to_string_lossy().to_string());}}}}out}
#[tauri::command]fn choose_game_dir()->String{default_game_dir().to_string_lossy().to_string()}
#[tauri::command]fn install_loader(loader:String,minecraft_version:String,loader_version:String,game_dir:String,java_path:String)->Result<String,String>{let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};std::fs::create_dir_all(&game).map_err(|e|e.to_string())?;let java=if java_path.trim().is_empty(){"java".to_string()}else{java_path};let client= reqwest::blocking::Client::builder().user_agent("NexoraLauncher/0.2").build().map_err(|e|e.to_string())?;let (url,args,installed)=match loader.as_str(){"Fabric"=>{let meta:serde_json::Value=client.get("https://meta.fabricmc.net/v2/versions/installer").send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().map_err(|e|e.to_string())?;let chosen=if loader_version=="latest"{meta.as_array().and_then(|a|a.iter().find(|x|x["stable"]==true)).and_then(|x|x["version"].as_str()).ok_or("Fabric installer version not found")?.to_string()}else{loader_version};let url=format!("https://maven.fabricmc.net/net/fabricmc/fabric-installer/{0}/fabric-installer-{0}.jar",chosen);(url,vec!["client".into(),"-dir".into(),game.to_string_lossy().to_string(),"-mcversion".into(),minecraft_version.clone(),"-loader".into(),"latest".into()],format!("Fabric for Minecraft {minecraft_version}"))},"Forge"=>{if loader_version=="latest"{return Err("Для Forge укажи точную версию, например 47.3.0 (для Minecraft 1.20.1).".into())}let v=format!("{minecraft_version}-{loader_version}");let url=format!("https://maven.minecraftforge.net/net/minecraftforge/forge/{v}/forge-{v}-installer.jar");(url,vec!["--installClient".into(),game.to_string_lossy().to_string()],format!("Forge {v}"))},"NeoForge"=>{if loader_version=="latest"{return Err("Для NeoForge укажи точную версию из официального списка, например 21.1.1.".into())}let v=if loader_version.starts_with(&minecraft_version){loader_version.clone()}else{loader_version.clone()};let url=format!("https://maven.neoforged.net/releases/net/neoforged/neoforge/{v}/neoforge-{v}-installer.jar");(url,vec!["--installClient".into(),game.to_string_lossy().to_string()],format!("NeoForge {v}"))},_=>return Err("Этот загрузчик пока не поддерживается автоматическим установщиком.".into())};let installer=game.join(format!("nexora-{loader}-installer.jar"));let mut response=client.get(&url).send().map_err(|e|format!("Не удалось скачать installer: {e}"))?.error_for_status().map_err(|e|format!("Installer не найден по URL {url}: {e}"))?;let mut file=std::fs::File::create(&installer).map_err(|e|e.to_string())?;response.copy_to(&mut file).map_err(|e|e.to_string())?;let output=Command::new(java).arg("-jar").arg(&installer).args(args).output().map_err(|e|format!("Не удалось запустить Java installer: {e}"))?;let _=std::fs::remove_file(&installer);if !output.status.success(){let err=String::from_utf8_lossy(&output.stderr);let out=String::from_utf8_lossy(&output.stdout);return Err(format!("Установщик завершился с ошибкой. {} {}",err,out));}Ok(format!("{installed} установлен. Проверь профиль в папке versions."))}

#[tauri::command]
fn install_optifine(installer_path:String,java_path:String)->Result<String,String>{
 let installer=PathBuf::from(installer_path);if !installer.is_file(){return Err("Укажи путь к скачанному OptiFine installer .jar".into());}
 let java=if java_path.trim().is_empty(){"java".to_string()}else{java_path};
 Command::new(java).arg("-jar").arg(&installer).spawn().map_err(|e|format!("Не удалось открыть OptiFine installer: {e}"))?;
 Ok("Официальный OptiFine installer запущен. Заверши установку в его окне.".into())
}
#[tauri::command]
fn install_curseforge_pack(archive_path:String,game_dir:String)->Result<String,String>{
 use std::io::Read;
 let path=PathBuf::from(archive_path);let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 std::fs::create_dir_all(&game).map_err(|e|e.to_string())?;
 let file=std::fs::File::open(&path).map_err(|e|format!("Не удалось открыть ZIP: {e}"))?;
 let mut archive=zip::ZipArchive::new(file).map_err(|e|format!("Некорректный ZIP модпака: {e}"))?;
 let mut manifest_file=archive.by_name("manifest.json").map_err(|_|"В ZIP нет manifest.json — нужен экспорт CurseForge modpack".to_string())?;
 let mut manifest_text=String::new();manifest_file.read_to_string(&mut manifest_text).map_err(|e|e.to_string())?;drop(manifest_file);
 let manifest:serde_json::Value=serde_json::from_str(&manifest_text).map_err(|e|format!("Ошибка manifest.json: {e}"))?;
 let entries=manifest["files"].as_array().ok_or("В manifest.json отсутствует список files")?;
 let ids:Vec<u64>=entries.iter().filter(|x|x["required"].as_bool().unwrap_or(true)).filter_map(|x|x["fileID"].as_u64()).collect();
 if ids.is_empty(){return Err("В этом модпаке нет обязательных файлов для загрузки.".into());}
 let client=reqwest::blocking::Client::builder().user_agent("NexoraLauncher/0.3").build().map_err(|e|e.to_string())?;
 let api="https://nexora-curseforge-api.onrender.com";
 let resolved:serde_json::Value=client.post(format!("{api}/api/curseforge/files/resolve")).json(&serde_json::json!({"fileIds":ids})).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|format!("CurseForge proxy: {e}"))?.json().map_err(|e|e.to_string())?;
 let files=resolved["data"].as_array().ok_or("CurseForge proxy вернул некорректный ответ")?;
 let mods=game.join("mods");std::fs::create_dir_all(&mods).map_err(|e|e.to_string())?;
 let mut downloaded=0usize;let mut unavailable=Vec::new();
 for f in files {let id=f["id"].as_u64().ok_or("CurseForge file ID missing")?;let mod_id=f["modId"].as_u64().ok_or("CurseForge mod ID missing")?;let name=f["fileName"].as_str().unwrap_or("mod.jar");
  if !f["downloadUrl"].as_bool().unwrap_or(false)||!f["isAvailable"].as_bool().unwrap_or(true){unavailable.push(name.to_string());continue;}
  let response=client.get(format!("{api}/api/curseforge/mods/{mod_id}/files/{id}/download")).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|format!("Не удалось скачать {name}: {e}"))?;
  let bytes=response.bytes().map_err(|e|e.to_string())?;std::fs::write(mods.join(name),&bytes).map_err(|e|e.to_string())?;downloaded+=1;
 }
 let mut overrides=0usize;
 for i in 0..archive.len(){let mut entry=archive.by_index(i).map_err(|e|e.to_string())?;let name=entry.name().replace('\\',"/");if let Some(rel)=name.strip_prefix("overrides/"){if rel.is_empty()||rel.split('/').any(|p|p==".."||p.is_empty()){continue;}let target=game.join(rel);if entry.is_dir(){std::fs::create_dir_all(&target).map_err(|e|e.to_string())?;}else{if let Some(parent)=target.parent(){std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;}let mut out=std::fs::File::create(target).map_err(|e|e.to_string())?;std::io::copy(&mut entry,&mut out).map_err(|e|e.to_string())?;overrides+=1;}}}
 let mc=manifest["minecraft"]["version"].as_str().unwrap_or("не указана");let loader=manifest["minecraft"]["modLoaders"].as_array().and_then(|a|a.first()).and_then(|x|x["id"].as_str()).unwrap_or("не указан");
 let warning=if unavailable.is_empty(){String::new()}else{format!(" Недоступные файлы: {}.",unavailable.join(", "))};
 Ok(format!("Импорт CurseForge завершён: загружено модов {downloaded}, файлов overrides {overrides}. Minecraft {mc}, загрузчик {loader}. Сначала установи соответствующий загрузчик в разделе «Установщик».{warning}"))
}


#[tauri::command]
fn get_minecraft_versions()->Result<Vec<String>,String>{
 let c=reqwest::blocking::Client::builder().user_agent("NexoraLauncher/1.0").build().map_err(|e|e.to_string())?;
 let m:serde_json::Value=c.get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json").send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().map_err(|e|e.to_string())?;
 Ok(m["versions"].as_array().ok_or("Некорректный version manifest")?.iter().filter_map(|v|Some(serde_json::json!({"id":v["id"].as_str()?,"type":v["type"].as_str().unwrap_or("release"),"releaseTime":v["releaseTime"].as_str().unwrap_or("")}))).collect())
}
#[tauri::command]
fn install_minecraft_version(minecraft_version:String,game_dir:String)->Result<String,String>{
 let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 let c=reqwest::blocking::Client::builder().user_agent("NexoraLauncher/1.0").build().map_err(|e|e.to_string())?;
 let manifest:serde_json::Value=c.get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json").send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().map_err(|e|e.to_string())?;
 let entry=manifest["versions"].as_array().and_then(|a|a.iter().find(|v|v["id"].as_str()==Some(minecraft_version.as_str()))).ok_or("Версия Minecraft отсутствует в официальном manifest")?;
 let meta_url=entry["url"].as_str().ok_or("У версии отсутствует metadata URL")?;
 let meta:serde_json::Value=c.get(meta_url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().map_err(|e|e.to_string())?;
 let vdir=game.join("versions").join(&minecraft_version);std::fs::create_dir_all(&vdir).map_err(|e|e.to_string())?;let existing_jar=vdir.join(format!("{minecraft_version}.jar"));let existing_json=vdir.join(format!("{minecraft_version}.json"));if existing_jar.is_file()&&existing_json.is_file(){return Ok(format!("Minecraft {minecraft_version} уже установлен."));}
 std::fs::write(vdir.join(format!("{minecraft_version}.json")),serde_json::to_vec_pretty(&meta).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let client_url=meta["downloads"]["client"]["url"].as_str().ok_or("У этой версии нет client download")?;
 let client_bytes=c.get(client_url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.bytes().map_err(|e|e.to_string())?;
 std::fs::write(vdir.join(format!("{minecraft_version}.jar")),&client_bytes).map_err(|e|e.to_string())?;
 let libs=game.join("libraries");let natives=vdir.join("natives");std::fs::create_dir_all(&libs).map_err(|e|e.to_string())?;std::fs::create_dir_all(&natives).map_err(|e|e.to_string())?;
 let mut lib_count=0usize;
 if let Some(items)=meta["libraries"].as_array(){for l in items{
  let artifact=&l["downloads"]["artifact"];
  if let (Some(url),Some(path))=(artifact["url"].as_str(),artifact["path"].as_str()){
   let target=libs.join(path);if let Some(p)=target.parent(){std::fs::create_dir_all(p).map_err(|e|e.to_string())?;}
   if !target.exists(){let b=c.get(url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|format!("Библиотека {path}: {e}"))?.bytes().map_err(|e|e.to_string())?;std::fs::write(&target,&b).map_err(|e|e.to_string())?;lib_count+=1;}
  }
  #[cfg(target_os="windows")] let native_key="windows";
  #[cfg(target_os="macos")] let native_key="osx";
  #[cfg(all(unix,not(target_os="macos")))] let native_key="linux";
  if let Some(classifier)=l["natives"][native_key].as_str(){
   let arch=if cfg!(target_pointer_width="64"){"64"}else{"32"};
   let classifier=classifier.replace("${arch}",arch);
   if let Some(n)=l["downloads"]["classifiers"][classifier.as_str()].as_object(){
    if let (Some(url),Some(path))=(n["url"].as_str(),n["path"].as_str()){
     let target=libs.join(path);if let Some(p)=target.parent(){std::fs::create_dir_all(p).map_err(|e|e.to_string())?;}
     if !target.exists(){let b=c.get(url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.bytes().map_err(|e|e.to_string())?;std::fs::write(&target,&b).map_err(|e|e.to_string())?;}
     let file=std::fs::File::open(&target).map_err(|e|e.to_string())?;let mut archive=zip::ZipArchive::new(file).map_err(|e|e.to_string())?;
     for i in 0..archive.len(){let mut z=archive.by_index(i).map_err(|e|e.to_string())?;let name=z.name().to_string();if name.starts_with("META-INF/")||name.split('/').any(|p|p==".."){continue;}let out=natives.join(&name);if z.is_dir(){std::fs::create_dir_all(&out).map_err(|e|e.to_string())?;}else{if let Some(p)=out.parent(){std::fs::create_dir_all(p).map_err(|e|e.to_string())?;}let mut dst=std::fs::File::create(out).map_err(|e|e.to_string())?;std::io::copy(&mut z,&mut dst).map_err(|e|e.to_string())?;}}
    }
   }
  }
 }}
 if let Some(ai)=meta.get("assetIndex"){
  if let (Some(id),Some(url))=(ai["id"].as_str(),ai["url"].as_str()){
   let idx:serde_json::Value=c.get(url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().map_err(|e|e.to_string())?;
   let idx_dir=game.join("assets").join("indexes");std::fs::create_dir_all(&idx_dir).map_err(|e|e.to_string())?;
   std::fs::write(idx_dir.join(format!("{id}.json")),serde_json::to_vec(&idx).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
   if let Some(objects)=idx["objects"].as_object(){let root=game.join("assets").join("objects");for (_name,obj) in objects{
    if let Some(hash)=obj["hash"].as_str(){if hash.len()<2{continue;}let target=root.join(&hash[..2]).join(hash);if !target.exists(){if let Some(p)=target.parent(){std::fs::create_dir_all(p).map_err(|e|e.to_string())?;}let url=format!("https://resources.download.minecraft.net/{}/{}",&hash[..2],hash);let b=c.get(url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.bytes().map_err(|e|e.to_string())?;std::fs::write(target,&b).map_err(|e|e.to_string())?;}}
   }}
  }
 }
 Ok(format!("Minecraft {minecraft_version} установлен: клиент, библиотеки ({lib_count} новых), natives и assets загружены. Можно запускать игру."))
}

#[tauri::command]fn launch_game(config:Config,account:Account)->Result<String,String>{let java=if config.java_path.trim().is_empty(){"java".to_string()}else{config.java_path};let game=if config.game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(config.game_dir)};let vdir=game.join("versions").join(&config.version);let jar=vdir.join(format!("{}.jar",config.version));let json=vdir.join(format!("{}.json",config.version));if !jar.exists()||!json.exists(){return Err(format!("Minecraft {} не установлен. Сначала установи эту версию в папку {}",config.version,vdir.display()));}let data:serde_json::Value=serde_json::from_slice(&std::fs::read(json).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;let main=data["mainClass"].as_str().ok_or("В version.json нет mainClass")?;let mut cp=vec![jar.to_string_lossy().to_string()];if let Some(ls)=data["libraries"].as_array(){for l in ls{if let Some(p)=l["downloads"]["artifact"]["path"].as_str(){cp.push(game.join("libraries").join(p).to_string_lossy().to_string());}}}let natives=vdir.join("natives");std::fs::create_dir_all(&natives).map_err(|e|e.to_string())?;let mut c=Command::new(java);c.arg(format!("-Xms{}M",config.memory_min.max(512))).arg(format!("-Xmx{}M",config.memory_max.max(config.memory_min))).arg(format!("-Djava.library.path={}",natives.display())).arg("-cp").arg(cp.join(if cfg!(windows){";"}else{":"})).arg(main).arg("--username").arg(&account.name).arg("--version").arg(&config.version).arg("--gameDir").arg(&game).arg("--assetsDir").arg(game.join("assets")).arg("--assetIndex").arg(data["assetIndex"]["id"].as_str().unwrap_or("legacy")).arg("--uuid").arg(&account.uuid).arg("--accessToken").arg("0").arg("--userType").arg(if account.account_type=="offline"{"legacy"}else{"msa"}).arg("--versionType").arg(data["type"].as_str().unwrap_or("release"));c.stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e|format!("Не удалось запустить Java: {e}"))?;Ok(format!("Java запущена для {}. Эта сборка ожидает заранее установленные библиотеки и assets.",account.name))}

#[tauri::command]
fn open_game_folder(kind:String,game_dir:String)->Result<String,String>{
 let base=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 let folder=match kind.as_str(){"mods"=>"mods","resourcepacks"=>"resourcepacks","saves"=>"saves","shaderpacks"=>"shaderpacks",_=>return Err("Неизвестная папка Minecraft".into())};
 let path=base.join(folder);std::fs::create_dir_all(&path).map_err(|e|e.to_string())?;
 #[cfg(target_os="windows")] Command::new("explorer").arg(&path).spawn().map_err(|e|e.to_string())?;
 #[cfg(target_os="macos")] Command::new("open").arg(&path).spawn().map_err(|e|e.to_string())?;
 #[cfg(all(unix,not(target_os="macos")))] Command::new("xdg-open").arg(&path).spawn().map_err(|e|e.to_string())?;
 Ok(path.to_string_lossy().to_string())
}
#[tauri::command]
fn install_optimization_pack(minecraft_version:String,game_dir:String)->Result<String,String>{
 let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 let versions=game.join("versions");
 let has_fabric=std::fs::read_dir(&versions).map_err(|_|"Сначала установи Fabric для выбранной версии Minecraft.".to_string())?.flatten().any(|e|{let n=e.file_name().to_string_lossy().to_lowercase();n.contains("fabric")&&n.contains(&minecraft_version)});
 if !has_fabric{return Err(format!("Для Minecraft {minecraft_version} не найден профиль Fabric. Установи Fabric в разделе «Ресурсы» и повтори."));}
 let mods=game.join("mods");std::fs::create_dir_all(&mods).map_err(|e|e.to_string())?;
 let client=reqwest::blocking::Client::builder().user_agent("NexoraLauncher/0.4 (https://github.com/bdfka/NexoraLauncher)").build().map_err(|e|e.to_string())?;
 let slugs=["fabric-api","sodium","lithium","ferritecore","immediatelyfast","entityculling","modernfix","moreculling","dynamic-fps","memoryleakfix","debugify","fastquit","krypton","smoothboot","badpackets","indium","reeses-sodium-options","sodium-extra","lambdynamiclights","sound-physics-remastered","enhanced-block-entities"];
 let mut installed=Vec::new();let mut skipped=Vec::new();
 for slug in slugs {
  let url=format!("https://api.modrinth.com/v2/project/{slug}/version?game_versions=%5B%22{}%22%5D&loaders=%5B%22fabric%22%5D",minecraft_version);
  let response=match client.get(&url).send(){Ok(r) if r.status().is_success()=>r,_=>{skipped.push(slug.to_string());continue;}};
  let list:serde_json::Value=match response.json(){Ok(v)=>v,Err(_)=>{skipped.push(slug.to_string());continue;}};
  let Some(ver)=list.as_array().and_then(|a|a.first()) else {skipped.push(slug.to_string());continue;};
  let Some(file)=ver["files"].as_array().and_then(|a|a.iter().find(|f|f["primary"].as_bool()==Some(true)).or_else(||a.first())) else {skipped.push(slug.to_string());continue;};
  let Some(download)=file["url"].as_str() else {skipped.push(slug.to_string());continue;};
  let filename=file["filename"].as_str().unwrap_or(&format!("{slug}.jar")).to_string();
  if mods.join(&filename).exists(){installed.push(format!("{slug} (уже есть)"));continue;}
  let bytes=match client.get(download).send().and_then(|r|r.error_for_status()).and_then(|r|r.bytes()){Ok(b)=>b,Err(_)=>{skipped.push(slug.to_string());continue;}};
  std::fs::write(mods.join(&filename),&bytes).map_err(|e|format!("Не удалось сохранить {filename}: {e}"))?;
  installed.push(slug.to_string());
 }
 if !installed.iter().any(|s|s.starts_with("fabric-api")){return Err(format!("Не удалось установить Fabric API для Minecraft {minecraft_version}. Остальные файлы не удалены. Установлено: {}.",installed.len()));}
 Ok(format!("Пакет оптимизации готов для Minecraft {minecraft_version}: {} модов установлено/уже было. Fabric API проверен. Не подошли или недоступны: {}. Перезапусти игру.",installed.len(),if skipped.is_empty(){"нет".into()}else{skipped.join(", ")}))
}


#[tauri::command]
fn get_installed_minecraft_versions(game_dir:String)->Result<Vec<String>,String>{
 let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 let root=game.join("versions");let mut found=Vec::new();
 if !root.exists(){return Ok(found);}
 for entry in std::fs::read_dir(root).map_err(|e|e.to_string())?{let entry=entry.map_err(|e|e.to_string())?;let name=entry.file_name().to_string_lossy().to_string();let dir=entry.path();if dir.join(format!("{name}.json")).is_file()&&dir.join(format!("{name}.jar")).is_file(){found.push(name);}}
 found.sort();Ok(found)
}
#[tauri::command]
fn install_modrinth_resource(project_id:String,resource_type:String,minecraft_version:String,loader:String,loader_version:String,game_dir:String,java_path:String,world_name:String)->Result<String,String>{
 if resource_type=="modpack"{return Err("Автоустановка Modrinth .mrpack пока не поддерживается.".into());}
 let game=if game_dir.trim().is_empty(){default_game_dir()}else{PathBuf::from(game_dir)};
 let base=game.join("versions").join(&minecraft_version);
 if !base.join(format!("{minecraft_version}.json")).is_file()||!base.join(format!("{minecraft_version}.jar")).is_file(){
  install_minecraft_version(minecraft_version.clone(),game.to_string_lossy().to_string())?;
 }
 let effective_loader=if loader=="Vanilla"{"Fabric".to_string()}else{loader.clone()};
 if resource_type=="mod"{
  let versions=game.join("versions");let mut loader_ready=false;
  if let Ok(entries)=std::fs::read_dir(&versions){for e in entries.flatten(){let n=e.file_name().to_string_lossy().to_lowercase();if n.contains(&minecraft_version.to_lowercase())&&((effective_loader=="Fabric"&&n.contains("fabric"))||(effective_loader=="Forge"&&n.contains("forge")&&!n.contains("neoforge"))||(effective_loader=="NeoForge"&&n.contains("neoforge"))){loader_ready=true;break;}}}
  if !loader_ready{install_loader(effective_loader.clone(),minecraft_version.clone(),if loader_version.trim().is_empty(){"latest".into()}else{loader_version},game.to_string_lossy().to_string(),java_path)?;}
 }
 let client=reqwest::blocking::Client::builder().user_agent("NexoraLauncher/1.0 (https://github.com/bdfka/NexoraLauncher)").build().map_err(|e|e.to_string())?;
 let url=format!("https://api.modrinth.com/v2/project/{}/version",project_id);
 let response=client.get(&url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|format!("Modrinth API: {e}"))?;
 let versions:serde_json::Value=response.json().map_err(|e|e.to_string())?;
 let wanted_loader=match effective_loader.as_str(){"Fabric"=>"fabric","Forge"=>"forge","NeoForge"=>"neoforge",_=>"fabric"};
 let version=versions.as_array().and_then(|a|a.iter().find(|v|{
  let compatible=v["game_versions"].as_array().map(|xs|xs.iter().any(|x|x.as_str()==Some(minecraft_version.as_str()))).unwrap_or(false);
  let loader_ok=resource_type!="mod"||v["loaders"].as_array().map(|xs|xs.iter().any(|x|x.as_str()==Some(wanted_loader))).unwrap_or(false);
  compatible&&loader_ok
 })).ok_or(format!("Для Minecraft {minecraft_version} и выбранного загрузчика не найден совместимый файл."))?;
 let file=version["files"].as_array().and_then(|a|a.iter().find(|f|f["primary"].as_bool()==Some(true)).or_else(||a.first())).ok_or("У версии Modrinth отсутствует файл для загрузки")?;
 let filename=file["filename"].as_str().ok_or("Modrinth не вернул имя файла")?;
 if filename.contains('/')||filename.contains('\\')||filename=="."||filename==".."{return Err("Некорректное имя файла от каталога.".into());}
 let download=file["url"].as_str().ok_or("Modrinth не вернул ссылку загрузки")?;
 let folder=match resource_type.as_str(){
  "mod"=>"mods","resourcepack"=>"resourcepacks","shader"=>"shaderpacks",
  "datapack"=>{if world_name.trim().is_empty()||world_name.contains('/')||world_name.contains('\\')||world_name=="."||world_name==".."{return Err("Укажи корректное имя существующего мира из папки saves.".into());} "datapacks"},
  _=>return Err("Неизвестный тип ресурса.".into())
 };
 let target_dir=if resource_type=="datapack"{game.join("saves").join(&world_name).join(folder)}else{game.join(folder)};
 if resource_type=="datapack"&&!game.join("saves").join(&world_name).is_dir(){return Err(format!("Мир '{}' не найден в папке saves.",world_name));}
 std::fs::create_dir_all(&target_dir).map_err(|e|e.to_string())?;
 let target=target_dir.join(filename);if target.exists(){return Ok(format!("{filename} уже установлен."));}
 let bytes=client.get(download).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|format!("Ошибка скачивания: {e}"))?.bytes().map_err(|e|e.to_string())?;
 std::fs::write(&target,&bytes).map_err(|e|e.to_string())?;
 Ok(format!("{} установлен для Minecraft {}: {} ({} байт). Перезапусти игру, если она открыта.",filename,minecraft_version,target.display(),bytes.len()))
}
\npub fn run(){tauri::Builder::default().invoke_handler(tauri::generate_handler![detect_java,choose_game_dir,get_minecraft_versions,get_installed_minecraft_versions,install_modrinth_resource,install_minecraft_version,install_loader,install_optifine,install_curseforge_pack,open_game_folder,install_optimization_pack,launch_game]).run(tauri::generate_context!()).expect("NexoraLauncher failed");}fn main(){run();}
