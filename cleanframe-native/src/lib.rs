slint::include_modules!();

mod blur;
mod display4k;

use std::rc::Rc;
use std::cell::RefCell;
use slint::{ComponentHandle, Model, VecModel};

pub struct WallpaperMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub credit: &'static str,
    pub desc: &'static str,
}

pub const WALLPAPERS: [WallpaperMeta; 15] = [
    WallpaperMeta { id: "misty", name: "Misty coast", credit: "4K UHD Landscape", desc: "Pacific coastal cliffs veiled in sea mist" },
    WallpaperMeta { id: "cove", name: "Quiet cove", credit: "4K UHD Landscape", desc: "Serene ocean cove with gentle surf" },
    WallpaperMeta { id: "forest", name: "Forest mist", credit: "4K UHD Landscape", desc: "Deep evergreen forest canopy in morning fog" },
    WallpaperMeta { id: "valley", name: "Mountain valley", credit: "4K UHD Landscape", desc: "Dramatic alpine valley panorama" },
    WallpaperMeta { id: "night", name: "Desert stars", credit: "4K UHD Landscape", desc: "Clear night sky over arid mountain ridges" },
    WallpaperMeta { id: "peaks", name: "Blue peaks", credit: "4K UHD Landscape", desc: "Snow-capped mountain range under clear air" },
    WallpaperMeta { id: "bridge", name: "Bridge at dusk", credit: "4K UHD Landscape", desc: "Suspension bridge in warm evening twilight" },
    WallpaperMeta { id: "ridge", name: "Sunlit ridges", credit: "4K UHD Landscape", desc: "Rolling sunlit mountain ridge silhouettes" },
    WallpaperMeta { id: "golden", name: "Golden hour", credit: "4K UHD Landscape", desc: "Warm sunset light sweeping across peaks" },
    WallpaperMeta { id: "summit", name: "Sunlit summits", credit: "4K UHD Landscape", desc: "High summits catching first light" },
    WallpaperMeta { id: "goldcoast", name: "Gold Coast dusk", credit: "4K UHD Landscape", desc: "Coastal twilight reflections on the ocean" },
    WallpaperMeta { id: "sydney", name: "Harbour twilight", credit: "4K UHD Landscape", desc: "Waterfront skyline along calm evening water" },
    WallpaperMeta { id: "amber", name: "Amber hills", credit: "4K UHD Landscape", desc: "Warm amber sunlight over rolling hills" },
    WallpaperMeta { id: "mint", name: "Turquoise wave", credit: "4K UHD Landscape", desc: "Crisp ocean swell in translucent teal" },
    WallpaperMeta { id: "alpine", name: "Alpine glow", credit: "4K UHD Landscape", desc: "High mountain alpenglow at sunrise" },
];



/// Dynamic on-the-fly blur for ANY custom wallpaper file from disk, gallery, or USB.
#[allow(dead_code)]
pub fn get_frost_for_custom_file(path: &str) -> Option<slint::Image> {
    let bytes = std::fs::read(path).ok()?;
    blur::blur_wallpaper_bytes(&bytes)
}

pub const APP_NAMES: [&str; 8] = [
    "SmartTube",
    "Spotify",
    "Apple TV",
    "Prime Video",
    "Netflix",
    "Aurora Store",
    "Projectivy Launcher",
    "Settings",
];

#[allow(dead_code)]
const APP_PACKAGES: [&str; 8] = [
    "org.smarttube.stable",
    "com.spotify.tv.android",
    "com.apple.atve.androidtv.appletv",
    "com.amazon.amazonvideo.livingroom",
    "com.netflix.ninja",
    "com.aurora.store",
    "com.spocky.projengmenu",
    "android.settings.SETTINGS",
];

const HDMI_IDS: [&str; 4] = ["hdmi1", "hdmi2", "hdmi3", "av"];
const HDMI_LABELS: [&str; 4] = ["HDMI 1 · Mac", "HDMI 2", "HDMI 3", "AV"];
const UTIL_LABELS: [&str; 3] = ["Art Mode", "All apps", "Settings"];

pub const BLUR_LEVEL_NAMES: [&str; 4] = ["Off", "Subtle", "Default", "Strong"];
pub const BLUR_LEVEL_DESCS: [&str; 4] = [
    "No blur · Crystal-clear transparent glass substrate",
    "Subtle diffusion · Light optical frost",
    "Default diffusion · Balanced silky frosted glass",
    "Strong diffusion · Deep frosted atmospheric glass",
];
pub const BLUR_RADII: [usize; 4] = [0, 16, 40, 75];

pub const REFRACTION_LEVEL_NAMES: [&str; 4] = ["Off", "Subtle", "Default", "Strong"];
pub const REFRACTION_LEVEL_DESCS: [&str; 4] = [
    "No refraction · Flat borderless glass substrate",
    "Subtle curvature · Gentle liquid bevel bend",
    "Default curvature · Balanced optical liquid glass bevel",
    "Strong curvature · Pronounced fluid lens edge refraction",
];
pub const REFRACTION_DISTANCES: [f32; 4] = [0.0, 14.0, 28.0, 48.0];

pub const FOCUS_REFRACTION_NAMES: [&str; 4] = ["Off", "Subtle", "Default", "Strong"];
pub const FOCUS_REFRACTION_DESCS: [&str; 4] = [
    "No edge refraction · Pure flat glass plate",
    "Subtle lens bend · Gentle optical deflection on bevel",
    "Default refraction · Balanced Apple Liquid Glass prism bevel",
    "Strong refraction · Deep refractive lens with chromatic dispersion",
];
pub const FOCUS_REFRACTION_DISTANCES: [f32; 4] = [0.0, 12.0, 26.0, 48.0];

pub const FOCUS_BLUR_NAMES: [&str; 4] = ["Off", "Subtle", "Default", "Strong"];
pub const FOCUS_BLUR_DESCS: [&str; 4] = [
    "Crystal clear · High-transparency optical substrate",
    "Subtle frost · Gentle micro-diffusion glow",
    "Default frost · Balanced silky frosted glass diffusion",
    "Strong frost · Deep atmospheric frosted glass diffusion",
];
pub const FOCUS_BLUR_RADII: [f32; 4] = [0.0, 8.0, 18.0, 32.0];

#[derive(Clone, Debug)]
pub struct FetchedWallpaper {
    pub id: String,
    pub source: String,
    pub category: String,
    pub title: String,
    pub credit: String,
    pub thumb_url: String,
    pub full_url: String,
}

#[derive(Default)]
pub struct AppState {
    pub active_zone: &'static str, // "apps" | "inputs" | "util" | "media"
    pub selected_app: usize,
    pub selected_input: usize,
    pub selected_util: usize,
    pub selected_setting: usize,
    pub selected_detail_option: i32, // -1: Back button, 0..N: options
    pub settings_open: bool,
    pub settings_detail: bool,
    pub current_group: &'static str,
    pub wallpaper_idx: usize,
    pub refraction: f32, // Default: 1.00 (Apple liquid-rust demo default)
    pub appearance_preset: &'static str, // Default: "Clear" (Apple kit Clear glass)
    pub transparency: f32, // Default: 0.00 (Clear)
    pub dark_mode: bool,
    pub increase_contrast: bool,
    pub reduce_motion: bool,
    pub reduce_transparency: bool,
    pub physics: bool,
    pub liquid_merge: bool,
    pub in_appearance_panel: bool,
    pub appearance_focus_index: i32,
    pub blur_level: usize,
    pub layout_mode: &'static str,
    pub typography: &'static str,
    pub material: &'static str,
    pub focus_style: &'static str,
    pub icon_pack: String,
    pub installed_icon_packs: Vec<(String, String)>,
    pub icon_pack_mappings: std::cell::RefCell<std::collections::HashMap<String, std::collections::HashMap<String, String>>>,
    pub stock_vector_icons: std::collections::HashMap<String, slint::Image>,
    pub app_icon_cache: std::cell::RefCell<std::collections::HashMap<String, slint::Image>>,
    pub art_mode: bool,
    pub art_saved_notice: bool,
    pub now_playing_visible: bool,
    pub now_playing_title: String,
    pub now_playing_artist: String,
    pub now_playing_playing: bool,
    pub all_apps_open: bool,
    pub selected_all_app: i32,
    pub all_apps_action_open: bool,
    pub selected_all_app_action: usize,
    pub master_apps: Vec<AppItem>,
    pub dock_pkgs: Vec<String>,
    pub hidden_pkgs: Vec<String>,
    pub show_hidden_apps: bool,
    pub pending_uninstall_pkg: Option<String>,
    pub detail_back_text: &'static str,
    pub wallpaper_source: &'static str,
    pub wallpaper_category: &'static str,
    pub auto_switch_secs: u64,
    pub last_switch_epoch: u64,
    pub live_fetch_seq: i32,
    pub last_live_timestamp: String,
    pub max_ui_w: u32,
    pub max_ui_h: u32,
    pub app: Option<slint::android::AndroidApp>,
    pub builtin_wallpaper_image: slint::Image,
    pub live_wallpaper_image: slint::Image,
    pub live_preview_image: slint::Image,
    pub live_title: String,
    pub live_credit: String,
    pub fetched_items: Vec<FetchedWallpaper>,
    pub selected_fetched_id: String,
    pub fetched_catalog_ts: String,
    pub fetched_batch_source: String,
    pub fetched_batch_category: String,
    pub is_fetching_batch: bool,
    pub is_fetching_full: bool,
    pub fetched_thumbs: std::cell::RefCell<std::collections::HashMap<String, slint::Image>>,
    pub cached_preview_key: std::cell::RefCell<String>,
    pub data_dir: Option<std::path::PathBuf>,
    pub saved_prefs_sig: std::cell::RefCell<String>,
    pub cached_builtin_idx: std::cell::RefCell<Option<usize>>,
    pub cached_live_ts: std::cell::RefCell<String>,
    pub cached_settings_sig: std::cell::RefCell<String>,
    pub cached_detail_sig: std::cell::RefCell<String>,
    pub cached_detail_layout: std::cell::RefCell<Option<(&'static str, usize)>>,
    pub detail_scroll_y: std::cell::Cell<f32>,
    pub base_blur_cache: std::cell::RefCell<std::collections::HashMap<(usize, usize), (Vec<u8>, slint::Image)>>,
    pub dock_frost_cache: std::cell::RefCell<Option<(usize, usize, u32, slint::Image, slint::Image)>>,
    pub focus_lens_cache: std::cell::RefCell<Option<(slint::Image, slint::Image, slint::Image)>>,
}

static PENDING_BG_APPS: std::sync::Mutex<Option<Vec<(String, String, Option<(Vec<u8>, u32)>)>>> = std::sync::Mutex::new(None);

fn rgba_packet_to_image(packet: &[u8]) -> Option<slint::Image> {
    if packet.len() < 8 { return None; }
    let w = i32::from_le_bytes([packet[0], packet[1], packet[2], packet[3]]);
    let h = i32::from_le_bytes([packet[4], packet[5], packet[6], packet[7]]);
    if w <= 0 || h <= 0 { return None; }
    let expected = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if packet.len() < 8 + expected { return None; }
    Some(blur::pixels_to_image(&packet[8..8 + expected], w as u32, h as u32))
}

#[cfg(target_os = "android")]
fn load_asset_wallpaper(app: &slint::android::AndroidApp, wp_id: &str, max_w: u32, max_h: u32) -> Option<slint::Image> {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return None; }
        let vm = jni::JavaVM::from_raw(vm_ptr).ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let loader = env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).ok()?.l().ok()?;
        let cls_name = env.new_string("com.cleanframe.tv.WallpaperAssets").ok()?;
        let cls_obj = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[(&cls_name).into()]).ok()?.l().ok()?;
        let cls: jni::objects::JClass = cls_obj.into();
        let id_str = env.new_string(wp_id).ok()?;
        let res = env.call_static_method(
            cls,
            "loadAssetWallpaperRgba",
            "(Landroid/content/Context;Ljava/lang/String;II)[B",
            &[(&activity).into(), (&id_str).into(), (max_w as i32).into(), (max_h as i32).into()],
        ).ok()?.l().ok()?;
        if res.as_raw().is_null() { return None; }
        let jbytes = jni::objects::JByteArray::from(res);
        let len = env.get_array_length(&jbytes).ok()? as usize;
        let mut raw_i8 = vec![0i8; len];
        env.get_byte_array_region(&jbytes, 0, &mut raw_i8).ok()?;
        let bytes: Vec<u8> = raw_i8.into_iter().map(|b| b as u8).collect();
        rgba_packet_to_image(&bytes)
    }
}

#[cfg(target_os = "android")]
fn load_file_wallpaper(app: &slint::android::AndroidApp, path: &std::path::Path, max_w: u32, max_h: u32) -> Option<slint::Image> {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return None; }
        let vm = jni::JavaVM::from_raw(vm_ptr).ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let loader = env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).ok()?.l().ok()?;
        let cls_name = env.new_string("com.cleanframe.tv.WallpaperAssets").ok()?;
        let cls_obj = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[(&cls_name).into()]).ok()?.l().ok()?;
        let cls: jni::objects::JClass = cls_obj.into();
        let p_str = env.new_string(path.to_string_lossy().as_ref()).ok()?;
        let res = env.call_static_method(
            cls,
            "loadFileWallpaperRgba",
            "(Ljava/lang/String;II)[B",
            &[(&p_str).into(), (max_w as i32).into(), (max_h as i32).into()],
        ).ok()?.l().ok()?;
        if res.as_raw().is_null() { return None; }
        let jbytes = jni::objects::JByteArray::from(res);
        let len = env.get_array_length(&jbytes).ok()? as usize;
        let mut raw_i8 = vec![0i8; len];
        env.get_byte_array_region(&jbytes, 0, &mut raw_i8).ok()?;
        let bytes: Vec<u8> = raw_i8.into_iter().map(|b| b as u8).collect();
        rgba_packet_to_image(&bytes)
    }
}

fn decode_live_wallpapers(app: &slint::android::AndroidApp, img_path: &std::path::Path, max_w: u32, max_h: u32) -> Option<(slint::Image, slint::Image)> {
    let main_img = load_file_wallpaper(app, img_path, max_w, max_h)?;
    let preview_img = load_file_wallpaper(app, img_path, 640, 360).unwrap_or_else(|| main_img.clone());
    Some((main_img, preview_img))
}

fn build_prefs_string(_win: &MainWindow, s: &AppState) -> String {
    format!(
        "wallpaper_idx={}\nwallpaper_source={}\nwallpaper_category={}\nauto_switch_secs={}\nlayout_mode={}\ntypography={}\nfocus_style={}\nicon_pack={}\ndark_mode={}\nincrease_contrast={}\nreduce_motion={}\ndock_pkgs={}\nhidden_pkgs={}\nselected_fetched_id={}\n",
        s.wallpaper_idx,
        s.wallpaper_source,
        s.wallpaper_category,
        s.auto_switch_secs,
        s.layout_mode,
        s.typography,
        s.focus_style,
        s.icon_pack.replace('\n', " "),
        s.dark_mode,
        s.increase_contrast,
        s.reduce_motion,
        s.dock_pkgs.join(","),
        s.hidden_pkgs.join(","),
        s.selected_fetched_id,
    )
}

fn save_prefs_if_dirty(win: &MainWindow, s: &AppState) {
    let Some(dir) = s.data_dir.clone() else { return; };
    let serialized = build_prefs_string(win, s);
    if *s.saved_prefs_sig.borrow() == serialized {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let tmp_path = dir.join("cleanframe_prefs.tmp");
    let final_path = dir.join("cleanframe_prefs.txt");
    if std::fs::write(&tmp_path, serialized.as_bytes()).is_ok() {
        let _ = std::fs::rename(&tmp_path, &final_path);
        *s.saved_prefs_sig.borrow_mut() = serialized;
    }
}

fn load_prefs_and_restore(win: &MainWindow, app: &slint::android::AndroidApp, s: &mut AppState) {
    let Some(dir) = s.data_dir.clone() else {
        update_dock_and_all_apps(win, s);
        return;
    };
    let prefs_path = dir.join("cleanframe_prefs.txt");
    let mut restored_dock_pkgs: Vec<String> = Vec::new();
    let mut has_dock_pkgs = false;

    if let Ok(content) = std::fs::read_to_string(&prefs_path) {
        for line in content.lines() {
            let Some((k, v)) = line.split_once('=') else { continue; };
            let v = v.trim();
            match k.trim() {
                "wallpaper_idx" => {
                    if let Ok(idx) = v.parse::<usize>() {
                        if idx < WALLPAPERS.len() { s.wallpaper_idx = idx; }
                    }
                }
                "wallpaper_source" => {
                    s.wallpaper_source = match v {
                        "Bing Daily" => "Bing Daily",
                        "4K Categories" => "4K Categories",
                        "Unsplash" => "Unsplash",
                        _ => "Built-in",
                    };
                }
                "wallpaper_category" => {
                    s.wallpaper_category = match v {
                        "Architecture" => "Architecture",
                        "Space & Night" => "Space & Night",
                        "Ocean & Coast" => "Ocean & Coast",
                        "Mountains" => "Mountains",
                        "Minimalist" => "Minimalist",
                        _ => "Nature & Mist",
                    };
                }
                "auto_switch_secs" => {
                    if let Ok(secs) = v.parse::<u64>() {
                        s.auto_switch_secs = match secs {
                            300 | 900 | 1800 | 3600 | 21600 | 86400 => secs,
                            _ => 0,
                        };
                    }
                }
                "layout_mode" => {
                    s.layout_mode = if v == "List" { "List" } else { "Dock" };
                }
                "typography" => {
                    s.typography = if v == "Roboto" {
                        "System Sans"
                    } else {
                        TYPOGRAPHY_FONTS.iter().copied().find(|&f| f == v).unwrap_or("Geist")
                    };
                }
                "focus_style" => {
                    s.focus_style = match v {
                        "Round" => "Round",
                        "Minimal Type" => "Minimal Type",
                        _ => "Glass Plate",
                    };
                }
                "icon_pack" => {
                    if !v.is_empty() { s.icon_pack = v.to_string(); }
                }
                "dark_mode" => s.dark_mode = v == "true",
                "increase_contrast" => s.increase_contrast = v == "true",
                "reduce_motion" => s.reduce_motion = v == "true",
                "dock_pkgs" => {
                    has_dock_pkgs = true;
                    for pkg in v.split(',') {
                        let p = pkg.trim();
                        if !p.is_empty() { restored_dock_pkgs.push(p.to_string()); }
                    }
                }
                "hidden_pkgs" => {
                    for pkg in v.split(',') {
                        let p = pkg.trim();
                        if !p.is_empty() && !s.hidden_pkgs.iter().any(|x| x == p) {
                            s.hidden_pkgs.push(p.to_string());
                        }
                    }
                }
                "selected_fetched_id" => {
                    s.selected_fetched_id = v.to_string();
                }
                _ => {}
            }
        }
    }

    if has_dock_pkgs && !restored_dock_pkgs.is_empty() {
        let mut new_dock = Vec::new();
        let mut extra_installed: Option<Vec<(String, String)>> = None;
        let fallback_icon = s.master_apps.first().map(|i| i.icon.clone()).unwrap_or_default();

        for pkg in &restored_dock_pkgs {
            if !s.master_apps.iter().any(|item| item.pkg.as_str() == pkg.as_str()) {
                // Lazily load ONLY the pinned custom app needed for Frame 1 Dock
                let list_ref = extra_installed.get_or_insert_with(|| query_installed_apps(app));
                if let Some((_, label)) = list_ref.iter().find(|(p, _)| p == pkg) {
                    let loaded_icon = load_app_icon_image(app, pkg, pkg, label, None, None);
                    let is_vec = loaded_icon.is_none();
                    let icon = loaded_icon.unwrap_or_else(|| fallback_icon.clone());
                    s.master_apps.push(AppItem {
                        id: pkg.clone().into(),
                        name: label.clone().into(),
                        pkg: pkg.clone().into(),
                        icon,
                        brand_color: slint::Color::from_rgb_u8(200, 210, 225),
                        in_dock: true,
                        is_vector: is_vec,
                        is_hidden: false,
                    });
                }
            }
            if s.master_apps.iter().any(|item| item.pkg.as_str() == pkg.as_str())
                && !s.hidden_pkgs.iter().any(|h| h == pkg)
                && !new_dock.contains(pkg)
            {
                new_dock.push(pkg.clone());
            }
        }
        if !new_dock.is_empty() {
            s.dock_pkgs = new_dock;
        }
    } else if !s.hidden_pkgs.is_empty() {
        let filtered: Vec<String> = s.dock_pkgs.iter().filter(|p| !s.hidden_pkgs.contains(p)).cloned().collect();
        if !filtered.is_empty() {
            s.dock_pkgs = filtered;
        }
    }

    if s.icon_pack != "CleanFrame default" && s.icon_pack != "Full Color" {
        s.installed_icon_packs = query_installed_icon_packs(app);
        apply_icon_pack_to_models(win, s, app);
    } else if s.icon_pack != "CleanFrame default" {
        apply_icon_pack_to_models(win, s, app);
    } else {
        update_dock_and_all_apps(win, s);
    }

    reload_fetched_catalog_if_changed(s);

    // Load ONLY the active Frame 1 wallpaper (~20ms via libjpeg-turbo inSampleSize)
    if s.wallpaper_source == "Built-in" {
        let wp_id = WALLPAPERS[s.wallpaper_idx.min(WALLPAPERS.len() - 1)].id;
        if let Some(img) = load_asset_wallpaper(app, wp_id, s.max_ui_w, s.max_ui_h) {
            s.builtin_wallpaper_image = img;
        }
        save_art_wallpaper_for_dream(app, s.wallpaper_idx);
    } else {
        let meta_path = dir.join("live_meta.txt");
        let img_path = dir.join("live_wallpaper.jpg");
        if meta_path.exists() && img_path.exists() {
            if let Ok(meta_str) = std::fs::read_to_string(&meta_path) {
                let lines: Vec<&str> = meta_str.lines().collect();
                if lines.len() >= 3 {
                    if let Some((main_img, preview_img)) = decode_live_wallpapers(app, &img_path, s.max_ui_w, s.max_ui_h) {
                        s.last_live_timestamp = lines[2].trim().to_string();
                        s.live_title = lines[0].trim().to_string();
                        s.live_credit = lines[1].trim().to_string();
                        if s.selected_fetched_id.is_empty() && lines.len() >= 4 {
                            s.selected_fetched_id = lines[3].trim().to_string();
                        }
                        s.live_wallpaper_image = main_img;
                        s.live_preview_image = preview_img;
                    }
                }
            }
        } else {
            let wp_id = WALLPAPERS[s.wallpaper_idx.min(WALLPAPERS.len() - 1)].id;
            if let Some(img) = load_asset_wallpaper(app, wp_id, s.max_ui_w, s.max_ui_h) {
                s.builtin_wallpaper_image = img;
            }
            s.is_fetching_batch = true;
            trigger_wallpaper_batch_fetch(app, s.wallpaper_source, 1, s.wallpaper_category, true);
        }
    }

    *s.saved_prefs_sig.borrow_mut() = build_prefs_string(win, s);
}

fn save_art_wallpaper_for_dream(app: &slint::android::AndroidApp, idx: usize) {
    let idx = idx.min(WALLPAPERS.len().saturating_sub(1));
    let wp = &WALLPAPERS[idx];
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let Ok(vm) = jni::JavaVM::from_raw(vm_ptr) else { return; };
        let Ok(mut env) = vm.attach_current_thread() else { return; };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let Ok(loader_val) = env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]) else { return; };
        let Ok(loader) = loader_val.l() else { return; };
        let Ok(cls_name) = env.new_string("com.cleanframe.tv.WallpaperAssets") else { return; };
        let Ok(cls_val) = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[(&cls_name).into()]) else { let _ = env.exception_clear(); return; };
        let Ok(cls_obj) = cls_val.l() else { return; };
        let cls: jni::objects::JClass = cls_obj.into();
        if let (Ok(s_id), Ok(s_title), Ok(s_credit)) = (env.new_string(wp.id), env.new_string(wp.name), env.new_string(wp.credit)) {
            if env.call_static_method(
                cls,
                "copyAssetArtAsync",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                &[(&activity).into(), (&s_id).into(), (&s_title).into(), (&s_credit).into()],
            ).is_err() {
                let _ = env.exception_clear();
            }
        }
    }
}

#[cfg(target_os = "android")]
#[cfg(target_os = "android")]
fn disable_soft_keyboard(app: &slint::android::AndroidApp) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let loader = match env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => {
                let _ = env.exception_clear();
                return;
            }
        };
        let Ok(cls_name) = env.new_string("com.cleanframe.tv.ImeBlocker") else { return; };
        let cls_obj = match env.call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[jni::objects::JValue::Object(&cls_name)],
        ) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => {
                let _ = env.exception_clear();
                return;
            }
        };
        let blocker_cls: jni::objects::JClass = cls_obj.into();
        if env.call_static_method(
            blocker_cls,
            "block",
            "(Landroid/app/Activity;)V",
            &[jni::objects::JValue::Object(&activity)],
        ).is_err() {
            let _ = env.exception_clear();
        }
    }
}

fn with_wallpaper_fetcher<F>(app: &slint::android::AndroidApp, f: F)
where
    F: FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>, jni::objects::JClass<'_>),
{
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() {
            return;
        }
        let Ok(vm) = jni::JavaVM::from_raw(vm_ptr) else { return; };
        let Ok(mut env) = vm.attach_current_thread() else { return; };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let loader = match env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => {
                let _ = env.exception_clear();
                return;
            }
        };
        let Ok(cls_name) = env.new_string("com.cleanframe.tv.WallpaperFetcher") else { return; };
        let cls_obj = match env.call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[jni::objects::JValue::Object(&cls_name)],
        ) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => {
                let _ = env.exception_clear();
                return;
            }
        };
        let fetcher_cls: jni::objects::JClass = cls_obj.into();
        f(&mut env, &activity, fetcher_cls);
    }
}

fn trigger_wallpaper_batch_fetch(
    app: &slint::android::AndroidApp,
    source: &str,
    page: i32,
    category: &str,
    apply_first: bool,
) {
    with_wallpaper_fetcher(app, |env, activity, fetcher_cls| {
        let Ok(src_str) = env.new_string(source) else { return; };
        let Ok(cat_str) = env.new_string(category) else { return; };
        if env.call_static_method(
            fetcher_cls,
            "fetchBatchAsync",
            "(Landroid/content/Context;Ljava/lang/String;ILjava/lang/String;Z)V",
            &[
                jni::objects::JValue::Object(activity),
                jni::objects::JValue::Object(&src_str),
                jni::objects::JValue::Int(page.max(1)),
                jni::objects::JValue::Object(&cat_str),
                jni::objects::JValue::Bool(if apply_first { 1 } else { 0 }),
            ],
        ).is_err() {
            let _ = env.exception_clear();
        }
    });
}

fn trigger_wallpaper_full_download(app: &slint::android::AndroidApp, item: &FetchedWallpaper) {
    with_wallpaper_fetcher(app, |env, activity, fetcher_cls| {
        let (Ok(s_id), Ok(s_full), Ok(s_fb), Ok(s_title), Ok(s_credit)) = (
            env.new_string(&item.id),
            env.new_string(&item.full_url),
            env.new_string(""),
            env.new_string(&item.title),
            env.new_string(&item.credit),
        ) else {
            return;
        };
        if env.call_static_method(
            fetcher_cls,
            "downloadFullAsync",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            &[
                jni::objects::JValue::Object(activity),
                jni::objects::JValue::Object(&s_id),
                jni::objects::JValue::Object(&s_full),
                jni::objects::JValue::Object(&s_fb),
                jni::objects::JValue::Object(&s_title),
                jni::objects::JValue::Object(&s_credit),
            ],
        ).is_err() {
            let _ = env.exception_clear();
        }
    });
}

fn reload_fetched_catalog_if_changed(s: &mut AppState) -> bool {
    let Some(dir) = s.data_dir.as_ref() else { return false; };
    let meta_path = dir.join("fetched_batch_meta.txt");
    let Ok(meta_str) = std::fs::read_to_string(&meta_path) else { return false; };
    let lines: Vec<&str> = meta_str.lines().collect();
    if lines.len() < 3 {
        return false;
    }
    let ts = lines[0].trim();
    if ts.is_empty() || ts == s.fetched_catalog_ts {
        return false;
    }
    let old_ids: Vec<String> = s.fetched_items.iter().map(|x| x.id.clone()).collect();
    s.fetched_catalog_ts = ts.to_string();
    s.fetched_batch_source = lines[1].trim().to_string();
    s.fetched_batch_category = lines[2].trim().to_string();
    s.is_fetching_batch = lines.get(5).map(|x| x.trim() == "loading").unwrap_or(false);

    let mut items = Vec::new();
    let cat_path = dir.join("fetched_catalog.txt");
    if let Ok(cat_str) = std::fs::read_to_string(&cat_path) {
        for line in cat_str.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 7 && !parts[0].trim().is_empty() {
                items.push(FetchedWallpaper {
                    id: parts[0].trim().to_string(),
                    source: parts[1].trim().to_string(),
                    category: parts[2].trim().to_string(),
                    title: parts[3].trim().to_string(),
                    credit: parts[4].trim().to_string(),
                    thumb_url: parts[5].trim().to_string(),
                    full_url: parts[6].trim().to_string(),
                });
            }
        }
    }
    let new_ids: Vec<String> = items.iter().map(|x| x.id.clone()).collect();
    s.fetched_items = items;
    if new_ids != old_ids {
        s.fetched_thumbs.borrow_mut().clear();
        s.cached_preview_key.borrow_mut().clear();
    }
    true
}

fn poll_new_fetched_thumbs(app: Option<&slint::android::AndroidApp>, s: &AppState) -> bool {
    let ids: Vec<String> = {
        let cached = s.fetched_thumbs.borrow();
        s.fetched_items
            .iter()
            .filter(|it| !cached.contains_key(&it.id))
            .map(|it| it.id.clone())
            .collect()
    };
    let mut loaded_any = false;
    for id in ids {
        if get_fetched_thumb_image(app, s, &id).is_some() {
            loaded_any = true;
        }
    }
    loaded_any
}

fn get_fetched_thumb_image(
    app: Option<&slint::android::AndroidApp>,
    s: &AppState,
    id: &str,
) -> Option<slint::Image> {
    if let Some(img) = s.fetched_thumbs.borrow().get(id) {
        return Some(img.clone());
    }
    let thumb_path = s.data_dir.as_ref()?.join("fetched_thumbs").join(format!("{}.jpg", id));
    if !thumb_path.exists() {
        return None;
    }
    let img = image::open(&thumb_path)
        .ok()
        .map(|dyn_img| {
            let rgba = dyn_img.to_rgba8();
            let (w, h) = rgba.dimensions();
            blur::pixels_to_image(rgba.as_raw(), w, h)
        })
        .or_else(|| app.and_then(|a| load_file_wallpaper(a, &thumb_path, 640, 360)))?;
    s.fetched_thumbs.borrow_mut().insert(id.to_string(), img.clone());
    Some(img)
}

fn static_feed_name(src: &str) -> &'static str {
    match src {
        "Bing Daily" => "Bing Daily",
        "Unsplash" => "Unsplash",
        _ => "4K Categories",
    }
}

fn apply_fetched_wallpaper(s: &mut AppState, app: &slint::android::AndroidApp, item_idx: usize) {
    let Some(item) = s.fetched_items.get(item_idx).cloned() else { return; };
    s.selected_fetched_id = item.id.clone();
    s.wallpaper_source = static_feed_name(&item.source);
    s.live_title = item.title.clone();
    s.live_credit = item.credit.clone();
    s.dock_frost_cache.borrow_mut().take();
    s.cached_live_ts.borrow_mut().clear();
    s.cached_preview_key.borrow_mut().clear();

    let cached_full = s
        .data_dir
        .as_ref()
        .map(|d| d.join("fetched_full").join(format!("{}.jpg", item.id)))
        .filter(|p| p.exists());
    if let Some(full_path) = cached_full {
        s.is_fetching_full = false;
        if let Some((main_img, preview_img)) = decode_live_wallpapers(app, &full_path, s.max_ui_w, s.max_ui_h) {
            s.live_wallpaper_image = main_img;
            s.live_preview_image = preview_img;
            s.last_live_timestamp = format!("cached_{}", item.id);
        }
    } else {
        s.is_fetching_full = true;
        if let Some(thumb) = get_fetched_thumb_image(Some(app), s, &item.id) {
            s.live_wallpaper_image = thumb.clone();
            s.live_preview_image = thumb;
            s.last_live_timestamp = format!("thumb_{}", item.id);
        }
    }

    trigger_wallpaper_full_download(app, &item);
}

impl AppState {

    pub fn get_frost_images(&self, _idx: usize) -> (slint::Image, slint::Image) {
        (slint::Image::default(), slint::Image::default())
    }

    pub fn get_frost_image(&self, _idx: usize) -> slint::Image {
        slint::Image::default()
    }

    pub fn get_focus_lens_images(&self) -> (slint::Image, slint::Image, slint::Image) {
        (slint::Image::default(), slint::Image::default(), slint::Image::default())
    }
}

fn get_candidates(package: &str) -> Vec<&str> {
    match package {
        "org.smarttube.stable" => vec![
            "org.smarttube.stable",
            "org.smarttube.beta",
            "com.google.android.youtube.tv",
            "com.google.android.youtube",
            "com.liskovsoft.videomanager",
            "com.teamsmart.videomanager.tv",
        ],
        "com.spotify.tv.android" => vec![
            "com.spotify.tv.android",
            "com.spotify.music",
            "com.spotify.mobile.android.ui",
        ],
        "com.amazon.amazonvideo.livingroom" => vec![
            "com.amazon.amazonvideo.livingroom",
            "com.amazon.avod.thirdpartyclient",
        ],
        "com.netflix.ninja" => vec![
            "com.netflix.ninja",
            "com.netflix.mediaclient",
        ],
        "com.apple.atve.androidtv.appletv" => vec![
            "com.apple.atve.androidtv.appletv",
            "com.apple.android.tv",
            "com.apple.android.music",
        ],
        "com.aurora.store" => vec![
            "com.aurora.store",
            "cm.aptoidetv.pt",
            "com.android.vending",
        ],
        "com.spocky.projengmenu" => vec![
            "com.spocky.projengmenu",
            "com.premium.tv.launcher.ui",
            "com.google.android.tvlauncher",
        ],
        "android.settings.SETTINGS" | "com.android.tv.settings" => vec![
            "com.android.tv.settings",
            "android.settings.SETTINGS",
        ],
        other => vec![other],
    }
}

#[cfg(target_os = "android")]
fn launch_package(app: &slint::android::AndroidApp, package: &str) {
    if package == "android.settings.SETTINGS" || package == "com.android.tv.settings" {
        launch_settings(app);
        return;
    }
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pm = match env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            Ok(val) => match val.l() {
                Ok(obj) => obj,
                Err(_) => return,
            },
            Err(_) => return,
        };

        let candidates = get_candidates(package);
        let mut final_intent = None;
        let mut launched_pkg = "";

        for cand in &candidates {
            let pkg_jstring = match env.new_string(cand) {
                Ok(s) => s,
                Err(_) => continue,
            };

            // 1. Try Leanback Launcher Intent first (required for TV apps like Netflix, Apple TV, SmartTube)
            let mut intent = match env.call_method(&pm, "getLeanbackLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&pkg_jstring).into()]) {
                Ok(val) => match val.l() {
                    Ok(obj) => if !obj.as_raw().is_null() { Some(obj) } else { None },
                    Err(_) => None,
                },
                Err(_) => None,
            };

            // 2. Fallback to standard launch intent
            if intent.is_none() {
                intent = match env.call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&pkg_jstring).into()]) {
                    Ok(val) => match val.l() {
                        Ok(obj) => if !obj.as_raw().is_null() { Some(obj) } else { None },
                        Err(_) => None,
                    },
                    Err(_) => None,
                };
            }

            if let Some(intent_obj) = intent {
                final_intent = Some(intent_obj);
                launched_pkg = cand;
                break;
            }
        }

        if let Some(intent_obj) = final_intent {
            let _ = env.call_method(&intent_obj, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);
            log::info!("Launching TV package: {} (target: {})", launched_pkg, package);
            let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent_obj).into()]);
        } else {
            log::warn!("Package not found on TV: {}, launching store search", package);
            let search_term = match package {
                p if p.contains("spotify") => "spotify",
                p if p.contains("amazon") || p.contains("prime") => "prime video",
                p if p.contains("netflix") => "netflix",
                p if p.contains("apple") => "apple tv",
                p if p.contains("youtube") || p.contains("smarttube") => "youtube",
                p if p.contains("plex") => "plex",
                p if p.contains("jellyfin") => "jellyfin",
                p if p.contains("disney") => "disney+",
                p if p.contains("tubi") => "tubi",
                p if p.contains("stremio") => "stremio",
                p if p.contains("store") || p.contains("aurora") => "aurora store",
                other => other.split('.').last().unwrap_or(other),
            };
            launch_store_search(app, search_term);
        }
    }
}

#[cfg(target_os = "android")]
fn launch_settings_env(env: &mut jni::JNIEnv, activity: &jni::objects::JObject) {
    let action = match env.new_string("android.settings.SETTINGS") {
        Ok(s) => s,
        Err(_) => return,
    };
    let intent_class = match env.find_class("android/content/Intent") {
        Ok(c) => c,
        Err(_) => return,
    };
    if let Ok(intent) = env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action).into()]) {
        let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);
        log::info!("Launching Android TV System Settings via fallback");
        let _ = env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent).into()]);
    }
}

#[cfg(target_os = "android")]
fn query_installed_icon_packs(app: &slint::android::AndroidApp) -> Vec<(String, String)> {
    let mut result = Vec::new();
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return result; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return result,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return result,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pm = match env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            Ok(val) => match val.l() {
                Ok(obj) => obj,
                Err(_) => return result,
            },
            Err(_) => return result,
        };

        let intent_class = match env.find_class("android/content/Intent") {
            Ok(c) => c,
            Err(_) => return result,
        };

        let mut seen = std::collections::HashSet::new();
        let actions = [
            "org.adw.launcher.THEMES",
            "com.novalauncher.THEME",
            "com.teslacoilsw.launcher.THEME",
            "com.anddoes.launcher.THEME",
            "com.gau.go.launcherex.theme",
            "com.fede.launcher.THEME_ICONPACK",
            "com.dlto.atom.launcher.THEME",
            "ginlemon.smartlauncher.THEMES",
            "com.sonymobile.home.ICON_PACK",
            "app.lawnchair.icons.THEME",
            "ch.deletescape.lawnchair.ICONPACK",
        ];

        for action in actions {
            if let Ok(act_str) = env.new_string(action) {
                if let Ok(intent_obj) = env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&act_str).into()]) {
                    if let Ok(list_val) = env.call_method(&pm, "queryIntentActivities", "(Landroid/content/Intent;I)Ljava/util/List;", &[(&intent_obj).into(), 0i32.into()]) {
                        if let Ok(list_obj) = list_val.l() {
                            if !list_obj.as_raw().is_null() {
                                if let Ok(size_val) = env.call_method(&list_obj, "size", "()I", &[]) {
                                    let size = size_val.i().unwrap_or(0);
                                    for i in 0..size {
                                        if let Ok(item_val) = env.call_method(&list_obj, "get", "(I)Ljava/lang/Object;", &[i.into()]) {
                                            if let Ok(resolve_info) = item_val.l() {
                                                if let Ok(act_info_val) = env.get_field(&resolve_info, "activityInfo", "Landroid/content/pm/ActivityInfo;") {
                                                    if let Ok(act_info) = act_info_val.l() {
                                                        if let Ok(pkg_val) = env.get_field(&act_info, "packageName", "Ljava/lang/String;") {
                                                            if let Ok(pkg_obj) = pkg_val.l() {
                                                                let pkg_opt = {
                                                                    let pkg_jstring = jni::objects::JString::from(pkg_obj);
                                                                    env.get_string(&pkg_jstring).map(|s| s.to_string_lossy().to_string()).ok()
                                                                };
                                                                if let Some(pkg) = pkg_opt {
                                                                    if pkg != "com.cleanframe.tv" && !seen.contains(&pkg) {
                                                                        seen.insert(pkg.clone());
                                                                        let mut label = pkg.clone();
                                                                        if let Ok(label_val) = env.call_method(&resolve_info, "loadLabel", "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;", &[(&pm).into()]) {
                                                                            if let Ok(label_obj) = label_val.l() {
                                                                                if !label_obj.as_raw().is_null() {
                                                                                    if let Ok(s_val) = env.call_method(&label_obj, "toString", "()Ljava/lang/String;", &[]) {
                                                                                        if let Ok(s_obj) = s_val.l() {
                                                                                            let lbl_opt = {
                                                                                                let s_j = jni::objects::JString::from(s_obj);
                                                                                                env.get_string(&s_j).map(|s| s.to_string_lossy().to_string()).ok()
                                                                                            };
                                                                                            if let Some(lbl) = lbl_opt {
                                                                                                label = lbl;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        result.push((pkg, label));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

#[cfg(not(target_os = "android"))]
fn query_installed_icon_packs(_app: &slint::android::AndroidApp) -> Vec<(String, String)> {
    vec![
        ("com.whicons.iconpack".to_string(), "Whicons (White Icons)".to_string()),
        ("com.delta.iconpack".to_string(), "Delta (Pastel Icons)".to_string()),
    ]
}

fn extract_xml_attr(part: &str, attr: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let pattern_space = format!("{} = {}", attr, quote);
        let pattern = format!("{}={}", attr, quote);
        let start = if let Some(idx) = part.find(&pattern) {
            Some(idx + pattern.len())
        } else if let Some(idx) = part.find(&pattern_space) {
            Some(idx + pattern_space.len())
        } else {
            None
        };
        if let Some(s) = start {
            let rest = &part[s..];
            if let Some(end) = rest.find(quote) {
                return Some(rest[..end].to_string());
            }
        }
    }
    None
}

fn parse_appfilter_xml_str(text: &str, map: &mut std::collections::HashMap<String, String>) {
    for part in text.split('<') {
        if part.starts_with("item ") {
            let comp_opt = extract_xml_attr(part, "component");
            let draw_opt = extract_xml_attr(part, "drawable");
            if let (Some(comp_raw), Some(draw)) = (comp_opt, draw_opt) {
                let mut comp = comp_raw.trim();
                if comp.starts_with("ComponentInfo{") && comp.ends_with('}') {
                    comp = &comp[14..comp.len() - 1];
                }
                let comp_clean = comp.trim().to_lowercase();
                if let Some((pkg, _act)) = comp_clean.split_once('/') {
                    map.insert(comp_clean.clone(), draw.clone());
                    map.entry(pkg.to_string()).or_insert_with(|| draw.clone());
                } else {
                    map.insert(comp_clean, draw);
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
fn parse_xml_resource_parser(
    env: &mut jni::JNIEnv,
    parser: &jni::objects::JObject,
    map: &mut std::collections::HashMap<String, String>,
) {
    loop {
        let event_val = match env.call_method(parser, "next", "()I", &[]) {
            Ok(v) => v.i().unwrap_or(1),
            Err(_) => break,
        };
        // 1 == END_DOCUMENT
        if event_val == 1 { break; }
        // 2 == START_TAG
        if event_val == 2 {
            if let Ok(name_val) = env.call_method(parser, "getName", "()Ljava/lang/String;", &[]) {
                if let Ok(name_obj) = name_val.l() {
                    let jname = jni::objects::JString::from(name_obj);
                    let tag_name = env.get_string(&jname).map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    if tag_name == "item" {
                        let count_val = env.call_method(parser, "getAttributeCount", "()I", &[]);
                        let count = count_val.map(|v| v.i().unwrap_or(0)).unwrap_or(0);
                        let mut comp_opt: Option<String> = None;
                        let mut draw_opt: Option<String> = None;
                        for i in 0..count {
                            if let Ok(name_val) = env.call_method(parser, "getAttributeName", "(I)Ljava/lang/String;", &[i.into()]) {
                                if let Ok(name_obj) = name_val.l() {
                                    if !name_obj.as_raw().is_null() {
                                        let attr_str = {
                                            let jn = jni::objects::JString::from(name_obj);
                                            env.get_string(&jn).map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
                                        };
                                        if attr_str == "component" {
                                            if let Ok(v_val) = env.call_method(parser, "getAttributeValue", "(I)Ljava/lang/String;", &[i.into()]) {
                                                if let Ok(v_obj) = v_val.l() {
                                                    if !v_obj.as_raw().is_null() {
                                                        let jv = jni::objects::JString::from(v_obj);
                                                        comp_opt = env.get_string(&jv).map(|s| s.to_string_lossy().to_string()).ok();
                                                    }
                                                }
                                            }
                                        } else if attr_str == "drawable" {
                                            if let Ok(v_val) = env.call_method(parser, "getAttributeValue", "(I)Ljava/lang/String;", &[i.into()]) {
                                                if let Ok(v_obj) = v_val.l() {
                                                    if !v_obj.as_raw().is_null() {
                                                        let jv = jni::objects::JString::from(v_obj);
                                                        draw_opt = env.get_string(&jv).map(|s| s.to_string_lossy().to_string()).ok();
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if let (Some(comp_raw), Some(draw)) = (comp_opt, draw_opt) {
                            let mut comp = comp_raw.trim();
                            if comp.starts_with("ComponentInfo{") && comp.ends_with('}') {
                                comp = &comp[14..comp.len() - 1];
                            }
                            let comp_clean = comp.trim().to_lowercase();
                            if let Some((pkg, _act)) = comp_clean.split_once('/') {
                                map.insert(comp_clean.clone(), draw.clone());
                                map.entry(pkg.to_string()).or_insert_with(|| draw.clone());
                            } else {
                                map.insert(comp_clean, draw);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
fn load_icon_pack_appfilter(app: &slint::android::AndroidApp, pack_pkg: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return map; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return map,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return map,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pack_jstr = match env.new_string(pack_pkg) {
            Ok(s) => s,
            Err(_) => return map,
        };

        // Try 1: Open from Assets (assets/appfilter.xml, etc.)
        let mut loaded = false;
        if let Ok(ctx_val) = env.call_method(&activity, "createPackageContext", "(Ljava/lang/String;I)Landroid/content/Context;", &[(&pack_jstr).into(), 2i32.into()]) {
            if let Ok(pack_ctx) = ctx_val.l() {
                if !pack_ctx.as_raw().is_null() {
                    if let Ok(assets_val) = env.call_method(&pack_ctx, "getAssets", "()Landroid/content/res/AssetManager;", &[]) {
                        if let Ok(assets) = assets_val.l() {
                            for fname in ["appfilter.xml", "appfilter_theme.xml", "theme_resources.xml", "appmap.xml"] {
                                if let Ok(fn_jstr) = env.new_string(fname) {
                                    if let Ok(is_val) = env.call_method(&assets, "open", "(Ljava/lang/String;)Ljava/io/InputStream;", &[(&fn_jstr).into()]) {
                                        if let Ok(is) = is_val.l() {
                                            if !is.as_raw().is_null() {
                                                let chunk_size = 32768;
                                                if let Ok(jbyte_arr) = env.new_byte_array(chunk_size) {
                                                    let mut buf = Vec::new();
                                                    let mut temp_buf = vec![0i8; chunk_size as usize];
                                                    loop {
                                                        if let Ok(n_val) = env.call_method(&is, "read", "([B)I", &[(&jbyte_arr).into()]) {
                                                            let n = n_val.i().unwrap_or(-1);
                                                            if n <= 0 { break; }
                                                            if env.get_byte_array_region(&jbyte_arr, 0, &mut temp_buf[..n as usize]).is_ok() {
                                                                let u8_slice: &[u8] = std::slice::from_raw_parts(temp_buf.as_ptr() as *const u8, n as usize);
                                                                buf.extend_from_slice(u8_slice);
                                                            } else {
                                                                break;
                                                            }
                                                        } else {
                                                            break;
                                                        }
                                                    }
                                                    let _ = env.call_method(&is, "close", "()V", &[]);
                                                    if !buf.is_empty() {
                                                        let text = String::from_utf8_lossy(&buf);
                                                        parse_appfilter_xml_str(&text, &mut map);
                                                        if !map.is_empty() {
                                                            loaded = true;
                                                            log::info!("Loaded {} appfilter mappings from assets/{} for {}", map.len(), fname, pack_pkg);
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            let _ = env.exception_clear();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                let _ = env.exception_clear();
            }
        } else {
            let _ = env.exception_clear();
        }

        if loaded {
            return map;
        }

        // Try 2: res/xml/appfilter (compiled XML in res/xml/)
        if let Ok(pm_val) = env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            if let Ok(pm) = pm_val.l() {
                if let Ok(res_val) = env.call_method(&pm, "getResourcesForApplication", "(Ljava/lang/String;)Landroid/content/res/Resources;", &[(&pack_jstr).into()]) {
                    if let Ok(res) = res_val.l() {
                        if let Ok(xml_type) = env.new_string("xml") {
                            for xml_name in ["appfilter", "appfilter_theme", "theme_resources", "appmap"] {
                                if let Ok(name_jstr) = env.new_string(xml_name) {
                                    if let Ok(id_val) = env.call_method(&res, "getIdentifier", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I", &[(&name_jstr).into(), (&xml_type).into(), (&pack_jstr).into()]) {
                                        let res_id = id_val.i().unwrap_or(0);
                                        if res_id != 0 {
                                            if let Ok(parser_val) = env.call_method(&res, "getXml", "(I)Landroid/content/res/XmlResourceParser;", &[res_id.into()]) {
                                                if let Ok(parser) = parser_val.l() {
                                                    if !parser.as_raw().is_null() {
                                                        parse_xml_resource_parser(&mut env, &parser, &mut map);
                                                        let _ = env.call_method(&parser, "close", "()V", &[]);
                                                        if !map.is_empty() {
                                                            log::info!("Loaded {} appfilter mappings from res/xml/{} for {}", map.len(), xml_name, pack_pkg);
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

#[cfg(not(target_os = "android"))]
fn load_icon_pack_appfilter(_app: &slint::android::AndroidApp, _pack_pkg: &str) -> std::collections::HashMap<String, String> {
    std::collections::HashMap::new()
}

#[cfg(target_os = "android")]
fn load_app_icon_rgba(
    app: &slint::android::AndroidApp,
    item_id: &str,
    pkg: &str,
    app_name: &str,
    icon_pack_pkg: Option<&str>,
    appfilter: Option<&std::collections::HashMap<String, String>>,
) -> Option<(Vec<u8>, u32)> {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return None; }
        let vm = jni::JavaVM::from_raw(vm_ptr).ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pm_val = env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]).ok()?;
        let pm = pm_val.l().ok()?;

        let mut drawable_opt: Option<jni::objects::JObject> = None;

        // 1. Try loading from external icon pack if specified
        if let Some(pack_pkg) = icon_pack_pkg {
            if let Ok(pack_str) = env.new_string(pack_pkg) {
                if let Ok(res_val) = env.call_method(&pm, "getResourcesForApplication", "(Ljava/lang/String;)Landroid/content/res/Resources;", &[(&pack_str).into()]) {
                    if let Ok(res) = res_val.l() {
                        let mut candidates: Vec<String> = Vec::new();

                        // A. Check appfilter.xml mappings
                        if let Some(map) = appfilter {
                            let pkg_lower = pkg.to_lowercase();
                            if let Some(target) = map.get(&pkg_lower) {
                                candidates.push(target.clone());
                            }
                            // Canonical TV-to-Mobile aliases
                            let alias = match pkg {
                                "org.smarttube.stable" | "com.liskovsoft.smarttubetv.beta" | "com.liskovsoft.videomanager" => Some("com.google.android.youtube"),
                                "com.spotify.tv.android" => Some("com.spotify.music"),
                                "com.netflix.ninja" => Some("com.netflix.mediaclient"),
                                "com.amazon.amazonvideo.livingroom" => Some("com.amazon.avod.thirdpartyclient"),
                                "com.apple.atve.androidtv.appletv" => Some("com.apple.android.tv"),
                                "android.settings.SETTINGS" | "settings" => Some("com.android.settings"),
                                "cm.aptoidetv.pt" => Some("cm.aptoide.pt"),
                                "org.jellyfin.androidtv" => Some("org.jellyfin.mobile"),
                                _ => None,
                            };
                            if let Some(al) = alias {
                                if let Some(target) = map.get(al) {
                                    if !candidates.contains(target) {
                                        candidates.push(target.clone());
                                    }
                                }
                            }
                        }

                        // B. Smart known aliases based on item_id
                        let id_aliases: &[&str] = match item_id {
                            "youtube" => &["youtube", "youtube_tv", "smarttube", "ic_youtube"],
                            "spotify" => &["spotify", "spotify_music", "ic_spotify"],
                            "appletv" => &["apple_tv", "appletv", "apple", "ic_apple_tv"],
                            "primevideo" => &["amazon_prime_video", "prime_video", "amazon_video", "primevideo", "amazon_prime"],
                            "netflix" => &["netflix", "ic_netflix"],
                            "aurora" => &["aurora_store", "aurora", "aurorastore"],
                            "plex" => &["plex", "plexamp"],
                            "settings" => &["settings", "generic_settings", "preferences", "tv_settings"],
                            "jellyfin" => &["jellyfin"],
                            "tubi" => &["tubi", "tubi_tv"],
                            "disneyplus" => &["disney_plus", "disneyplus", "disney"],
                            "stremio" => &["stremio"],
                            "livetv" => &["live_tv", "livetv"],
                            "mediaplayer" => &["media_player", "mediaplayer", "gallery"],
                            "aptoide" => &["aptoide_tv", "aptoide"],
                            "projectivy" => &["projectivy", "projectivy_launcher", "launcher"],
                            _ => &[],
                        };
                        for a in id_aliases {
                            if !candidates.contains(&a.to_string()) {
                                candidates.push(a.to_string());
                            }
                        }

                        // C. Item Name variations (e.g. "Prime Video" -> "prime_video")
                        let clean_name = app_name.to_lowercase().replace(' ', "_").replace('+', "_plus").replace('-', "_");
                        if !clean_name.is_empty() && !candidates.contains(&clean_name) {
                            candidates.push(clean_name.clone());
                            let compact = clean_name.replace('_', "");
                            if !candidates.contains(&compact) {
                                candidates.push(compact);
                            }
                        }

                        // D. Clean package & short name
                        let clean_pkg = pkg.replace('.', "_").to_lowercase();
                        if !candidates.contains(&clean_pkg) {
                            candidates.push(clean_pkg);
                        }

                        let short_name = pkg.split('.').last().unwrap_or(pkg).to_lowercase();
                        if !candidates.contains(&short_name) {
                            candidates.push(short_name);
                        }

                        // Try resolving each candidate
                        if let Ok(def_type) = env.new_string("drawable") {
                            for cand in &candidates {
                                if let Ok(name_str) = env.new_string(cand) {
                                    if let Ok(id_val) = env.call_method(&res, "getIdentifier", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I", &[(&name_str).into(), (&def_type).into(), (&pack_str).into()]) {
                                        let id = id_val.i().unwrap_or(0);
                                        if id != 0 {
                                            if let Ok(d_val) = env.call_method(&res, "getDrawable", "(I)Landroid/graphics/drawable/Drawable;", &[id.into()]) {
                                                if let Ok(d) = d_val.l() {
                                                    if !d.as_raw().is_null() {
                                                        drawable_opt = Some(d);
                                                        break;
                                                    }
                                                }
                                            } else {
                                                let _ = env.exception_clear();
                                            }
                                        }
                                    } else {
                                        let _ = env.exception_clear();
                                    }
                                }
                            }
                        }
                    }
                } else {
                    let _ = env.exception_clear();
                }
            }
        }

        // 2. Fallback to system application icon
        if drawable_opt.is_none() {
            if let Ok(pkg_str) = env.new_string(pkg) {
                if let Ok(d_val) = env.call_method(&pm, "getApplicationIcon", "(Ljava/lang/String;)Landroid/graphics/drawable/Drawable;", &[(&pkg_str).into()]) {
                    if let Ok(d) = d_val.l() {
                        if !d.as_raw().is_null() {
                            drawable_opt = Some(d);
                        }
                    }
                } else {
                    let _ = env.exception_clear();
                }
            }
        }

        let drawable = drawable_opt?;

        // 3. Render Drawable into Bitmap (128x128 ARGB_8888 for high definition clarity)
        let size = 128i32;
        let config_class = env.find_class("android/graphics/Bitmap$Config").ok()?;
        let argb_field = env.get_static_field(&config_class, "ARGB_8888", "Landroid/graphics/Bitmap$Config;").ok()?;
        let argb_obj = argb_field.l().ok()?;

        let bmp_class = env.find_class("android/graphics/Bitmap").ok()?;
        let bmp_val = env.call_static_method(&bmp_class, "createBitmap", "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;", &[size.into(), size.into(), (&argb_obj).into()]).ok()?;
        let bmp = bmp_val.l().ok()?;

        let canvas_class = env.find_class("android/graphics/Canvas").ok()?;
        let canvas = env.new_object(canvas_class, "(Landroid/graphics/Bitmap;)V", &[(&bmp).into()]).ok()?;

        let _ = env.call_method(&drawable, "setBounds", "(IIII)V", &[0i32.into(), 0i32.into(), size.into(), size.into()]);
        let _ = env.call_method(&drawable, "draw", "(Landroid/graphics/Canvas;)V", &[(&canvas).into()]);

        let byte_buffer_class = env.find_class("java/nio/ByteBuffer").ok()?;
        let buf_val = env.call_static_method(byte_buffer_class, "allocate", "(I)Ljava/nio/ByteBuffer;", &[(size * size * 4).into()]).ok()?;
        let buf = buf_val.l().ok()?;

        let _ = env.call_method(&bmp, "copyPixelsToBuffer", "(Ljava/nio/Buffer;)V", &[(&buf).into()]);
        let array_val = env.call_method(&buf, "array", "()[B", &[]).ok()?;
        let jbytes = jni::objects::JByteArray::from(array_val.l().ok()?);

        let len = env.get_array_length(&jbytes).ok()? as usize;
        let mut raw_i8 = vec![0i8; len];
        env.get_byte_array_region(&jbytes, 0, &mut raw_i8).ok()?;
        let raw_pixels: Vec<u8> = raw_i8.into_iter().map(|b| b as u8).collect();

        Some((raw_pixels, size as u32))
    }
}

#[cfg(target_os = "android")]
fn load_app_icon_image(
    app: &slint::android::AndroidApp,
    item_id: &str,
    pkg: &str,
    app_name: &str,
    icon_pack_pkg: Option<&str>,
    appfilter: Option<&std::collections::HashMap<String, String>>,
) -> Option<slint::Image> {
    load_app_icon_rgba(app, item_id, pkg, app_name, icon_pack_pkg, appfilter)
        .map(|(pixels, sz)| blur::pixels_to_image(&pixels, sz, sz))
}

#[cfg(not(target_os = "android"))]
fn load_app_icon_image(
    _app: &slint::android::AndroidApp,
    _item_id: &str,
    _pkg: &str,
    _app_name: &str,
    _icon_pack_pkg: Option<&str>,
    _appfilter: Option<&std::collections::HashMap<String, String>>,
) -> Option<slint::Image> {
    None
}

#[cfg(target_os = "android")]
fn launch_store_search(app: &slint::android::AndroidApp, query: &str) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let uri_class = match env.find_class("android/net/Uri") {
            Ok(c) => c,
            Err(_) => return,
        };
        let uri_str = match env.new_string(format!("market://search?q={}", query)) {
            Ok(s) => s,
            Err(_) => return,
        };
        let uri_obj = match env.call_static_method(uri_class, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&uri_str).into()]) {
            Ok(val) => match val.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => return,
        };

        let intent_class = match env.find_class("android/content/Intent") {
            Ok(c) => c,
            Err(_) => return,
        };
        let action_view = match env.new_string("android.intent.action.VIEW") {
            Ok(s) => s,
            Err(_) => return,
        };
        if let Ok(intent) = env.new_object(intent_class, "(Ljava/lang/String;Landroid/net/Uri;)V", &[(&action_view).into(), (&uri_obj).into()]) {
            let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);
            let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent).into()]);
        }
    }
}

#[cfg(not(target_os = "android"))]
fn launch_store_search(_app: &slint::android::AndroidApp, query: &str) {
    println!("Mock launch store search for: {}", query);
}

#[cfg(target_os = "android")]
fn query_installed_apps(app: &slint::android::AndroidApp) -> Vec<(String, String)> {
    let mut result = Vec::new();
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return result; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return result,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return result,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pm = match env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            Ok(val) => match val.l() {
                Ok(obj) => obj,
                Err(_) => return result,
            },
            Err(_) => return result,
        };

        let action_main = match env.new_string("android.intent.action.MAIN") {
            Ok(s) => s,
            Err(_) => return result,
        };
        let cat_leanback = match env.new_string("android.intent.category.LEANBACK_LAUNCHER") {
            Ok(s) => s,
            Err(_) => return result,
        };
        let cat_launcher = match env.new_string("android.intent.category.LAUNCHER") {
            Ok(s) => s,
            Err(_) => return result,
        };

        let intent_class = match env.find_class("android/content/Intent") {
            Ok(c) => c,
            Err(_) => return result,
        };

        let mut seen_packages = std::collections::HashSet::new();

        for cat in [&cat_leanback, &cat_launcher] {
            if let Ok(intent_obj) = env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action_main).into()]) {
                let _ = env.call_method(&intent_obj, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[cat.into()]);
                if let Ok(list_val) = env.call_method(&pm, "queryIntentActivities", "(Landroid/content/Intent;I)Ljava/util/List;", &[(&intent_obj).into(), 0i32.into()]) {
                    if let Ok(list_obj) = list_val.l() {
                        if !list_obj.as_raw().is_null() {
                            if let Ok(size_val) = env.call_method(&list_obj, "size", "()I", &[]) {
                                let size = size_val.i().unwrap_or(0);
                                for i in 0..size {
                                    if let Ok(item_val) = env.call_method(&list_obj, "get", "(I)Ljava/lang/Object;", &[i.into()]) {
                                        if let Ok(resolve_info) = item_val.l() {
                                            if let Ok(act_info_val) = env.get_field(&resolve_info, "activityInfo", "Landroid/content/pm/ActivityInfo;") {
                                                if let Ok(act_info) = act_info_val.l() {
                                                    if let Ok(pkg_val) = env.get_field(&act_info, "packageName", "Ljava/lang/String;") {
                                                        if let Ok(pkg_obj) = pkg_val.l() {
                                                            let pkg_jstring = jni::objects::JString::from(pkg_obj);
                                                            let pkg_opt = match env.get_string(&pkg_jstring) {
                                                                Ok(s) => Some(s.to_string_lossy().to_string()),
                                                                Err(_) => None,
                                                            };
                                                            if let Some(pkg) = pkg_opt {
                                                                if pkg != "com.cleanframe.tv" && !seen_packages.contains(&pkg) {
                                                                    seen_packages.insert(pkg.clone());
                                                                    let mut app_label = pkg.clone();
                                                                    if let Ok(label_val) = env.call_method(&resolve_info, "loadLabel", "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;", &[(&pm).into()]) {
                                                                        if let Ok(label_obj) = label_val.l() {
                                                                            if !label_obj.as_raw().is_null() {
                                                                                if let Ok(str_val) = env.call_method(&label_obj, "toString", "()Ljava/lang/String;", &[]) {
                                                                                    if let Ok(str_obj) = str_val.l() {
                                                                                        let str_j = jni::objects::JString::from(str_obj);
                                                                                        let label_opt = match env.get_string(&str_j) {
                                                                                            Ok(s) => Some(s.to_string_lossy().to_string()),
                                                                                            Err(_) => None,
                                                                                        };
                                                                                        if let Some(lbl) = label_opt {
                                                                                            app_label = lbl;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    result.push((pkg, app_label));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

#[cfg(not(target_os = "android"))]
fn query_installed_apps(_app: &slint::android::AndroidApp) -> Vec<(String, String)> {
    Vec::new()
}

fn apply_icon_pack_to_models(win: &MainWindow, s: &mut AppState, app: &slint::android::AndroidApp) {
    s.app_icon_cache.borrow_mut().clear();

    let is_custom = s.icon_pack != "CleanFrame default" && s.icon_pack != "Full Color";
    win.set_current_icon_pack(s.icon_pack.clone().into());
    win.set_is_custom_icon_pack(is_custom);

    let icon_pack_pkg: Option<String> = if s.icon_pack == "CleanFrame default" || s.icon_pack == "Full Color" || s.icon_pack == "System Default" {
        None
    } else {
        s.installed_icon_packs.iter().find(|(p, name)| *name == s.icon_pack || *p == s.icon_pack).map(|(p, _)| p.clone())
    };

    if let Some(ref pack_pkg) = icon_pack_pkg {
        if !s.icon_pack_mappings.borrow().contains_key(pack_pkg) {
            let mappings = load_icon_pack_appfilter(app, pack_pkg);
            s.icon_pack_mappings.borrow_mut().insert(pack_pkg.clone(), mappings);
        }
    }

    let appfilter_opt = if let Some(ref pack_pkg) = icon_pack_pkg {
        s.icon_pack_mappings.borrow().get(pack_pkg).cloned()
    } else {
        None
    };

    for item in &mut s.master_apps {
        if s.icon_pack == "CleanFrame default" || s.icon_pack == "Full Color" {
            if let Some(svg) = s.stock_vector_icons.get(&item.pkg.to_string()) {
                item.icon = svg.clone();
                item.is_vector = true;
            }
        } else {
            let cache_key = format!("{}:{}:{}", s.icon_pack, item.id, item.pkg);
            let mut cache = s.app_icon_cache.borrow_mut();
            if let Some(cached) = cache.get(&cache_key) {
                item.icon = cached.clone();
                item.is_vector = false;
            } else {
                let loaded = load_app_icon_image(
                    app,
                    item.id.as_str(),
                    item.pkg.as_str(),
                    item.name.as_str(),
                    icon_pack_pkg.as_deref(),
                    appfilter_opt.as_ref(),
                );
                let (chosen, vec_flag) = match loaded {
                    Some(img) => (img, false),
                    None => (item.icon.clone(), item.is_vector),
                };
                cache.insert(cache_key, chosen.clone());
                item.icon = chosen;
                item.is_vector = vec_flag;
            }
        }
    }
    update_dock_and_all_apps(win, s);
}

fn update_dock_and_all_apps(win: &MainWindow, s: &mut AppState) {
    if s.show_hidden_apps && s.hidden_pkgs.is_empty() {
        s.show_hidden_apps = false;
    }

    let all_model = Rc::new(slint::VecModel::default());
    let mut visible_hidden_count = 0usize;

    for item in &mut s.master_apps {
        let pkg = item.pkg.to_string();
        let is_hidden = s.hidden_pkgs.iter().any(|p| p == &pkg);
        let in_dock = !is_hidden && s.dock_pkgs.iter().any(|p| p == &pkg);
        item.in_dock = in_dock;
        item.is_hidden = is_hidden;
        if is_hidden {
            visible_hidden_count += 1;
        }
        if (s.show_hidden_apps && is_hidden) || (!s.show_hidden_apps && !is_hidden) {
            all_model.push(item.clone());
        }
    }

    let dock_model = Rc::new(slint::VecModel::default());
    for pkg in &s.dock_pkgs {
        if !s.hidden_pkgs.iter().any(|h| h == pkg) {
            if let Some(item) = s.master_apps.iter().find(|it| it.pkg.as_str() == pkg.as_str()) {
                let mut d = item.clone();
                d.in_dock = true;
                d.is_hidden = false;
                dock_model.push(d);
            }
        }
    }

    let all_count = all_model.row_count();
    let dock_count = dock_model.row_count();
    win.set_all_apps_list(all_model.into());
    win.set_apps(dock_model.into());
    win.set_hidden_apps_count(visible_hidden_count as i32);
    win.set_show_hidden_apps(s.show_hidden_apps);

    if dock_count > 0 && s.selected_app >= dock_count {
        s.selected_app = dock_count - 1;
    }
    if all_count == 0 {
        s.selected_all_app = if visible_hidden_count > 0 || s.show_hidden_apps { -1 } else { 0 };
    } else if s.selected_all_app >= all_count as i32 {
        s.selected_all_app = (all_count as i32) - 1;
    }
}

fn detail_row(id: &str, kind: &str, title: &str, desc: &str, value_text: &str, active: bool) -> DetailOption {
    DetailOption {
        id: id.into(),
        kind: kind.into(),
        title: title.into(),
        desc: desc.into(),
        value_text: value_text.into(),
        active,
        segments: Default::default(),
        selected_seg: 0,
        x_pos: 0.0,
        y_pos: 0.0,
        row_w: 392.0,
        row_h: 48.0,
        thumbnail: Default::default(),
    }
}

fn detail_slider(id: &str, title: &str, value_text: &str, active: bool, segs: &[&str], selected_seg: usize) -> DetailOption {
    let seg_model: Rc<VecModel<slint::SharedString>> = Rc::new(VecModel::from(
        segs.iter().map(|&s| slint::SharedString::from(s)).collect::<Vec<_>>(),
    ));
    DetailOption {
        id: id.into(),
        kind: "slider".into(),
        title: title.into(),
        desc: "".into(),
        value_text: value_text.into(),
        active,
        segments: seg_model.into(),
        selected_seg: selected_seg as i32,
        x_pos: 0.0,
        y_pos: 0.0,
        row_w: 392.0,
        row_h: 78.0,
        thumbnail: Default::default(),
    }
}

fn detail_thumb(
    id: &str,
    title: &str,
    thumb: Option<slint::Image>,
    value_text: &str,
    active: bool,
) -> DetailOption {
    DetailOption {
        id: id.into(),
        kind: "thumb".into(),
        title: title.into(),
        desc: "".into(),
        value_text: value_text.into(),
        active,
        segments: Default::default(),
        selected_seg: 0,
        x_pos: 0.0,
        y_pos: 0.0,
        row_w: 192.0,
        row_h: 108.0,
        thumbnail: thumb.unwrap_or_default(),
    }
}

fn rebuild_all_app_actions(win: &MainWindow, s: &mut AppState) {
    let list = Rc::new(VecModel::default());
    if s.selected_all_app < 0 {
        win.set_all_app_actions(list.into());
        return;
    }
    let catalog = win.get_all_apps_list();
    let Some(item) = catalog.row_data(s.selected_all_app as usize) else {
        win.set_all_app_actions(list.into());
        return;
    };
    let pkg = item.pkg.to_string();
    let is_virtual_settings = pkg == "android.settings.SETTINGS" || pkg == "settings";

    if item.is_hidden {
        list.push(detail_row("toggle_hide", "nav", "Restore to Launcher", "", "", false));
        list.push(detail_row("launch", "nav", "Launch Application", "", "", false));
        list.push(detail_row("app_info", "nav", "App Info & Storage", "", "", false));
        if !is_virtual_settings {
            list.push(detail_row("uninstall", "nav", "Uninstall Application", "", "", false));
        }
    } else {
        list.push(detail_row("launch", "nav", "Launch Application", "", "", false));
        let dock_title = if item.in_dock { "Remove from Home Dock" } else { "Add to Home Dock" };
        list.push(detail_row("toggle_dock", "nav", dock_title, "", "", item.in_dock));
        if item.in_dock && s.dock_pkgs.len() > 1 {
            if let Some(pos) = s.dock_pkgs.iter().position(|p| p == &pkg) {
                let order_val = format!("{} of {}", pos + 1, s.dock_pkgs.len());
                list.push(detail_row("dock_order", "cycle", "Home Dock Order", "", &order_val, true));
            }
        }
        list.push(detail_row("toggle_hide", "nav", "Hide from Launcher", "", "", false));
        list.push(detail_row("app_info", "nav", "App Info & Storage", "", "", false));
        if !is_virtual_settings {
            list.push(detail_row("uninstall", "nav", "Uninstall Application", "", "", false));
        }
    }

    let row_cnt = list.row_count();
    if row_cnt > 0 && s.selected_all_app_action >= row_cnt {
        s.selected_all_app_action = row_cnt - 1;
    }
    win.set_all_app_actions(list.into());
}

fn step_dock_reorder(win: &MainWindow, s: &mut AppState, delta: i32) {
    if s.selected_all_app < 0 { return; }
    let catalog = win.get_all_apps_list();
    let Some(item) = catalog.row_data(s.selected_all_app as usize) else { return; };
    let pkg = item.pkg.to_string();
    let Some(pos) = s.dock_pkgs.iter().position(|p| p == &pkg) else { return; };
    if s.dock_pkgs.len() <= 1 { return; }
    let new_pos = (pos as i32 + delta).clamp(0, s.dock_pkgs.len().saturating_sub(1) as i32) as usize;
    if new_pos == pos { return; }

    let active_pkg = s.dock_pkgs.get(s.selected_app).cloned();
    let moved = s.dock_pkgs.remove(pos);
    s.dock_pkgs.insert(new_pos, moved);
    if let Some(ap) = active_pkg {
        if let Some(np) = s.dock_pkgs.iter().position(|p| p == &ap) {
            s.selected_app = np;
        }
    }

    update_dock_and_all_apps(win, s);
    rebuild_all_app_actions(win, s);
}

fn execute_all_app_action(win: &MainWindow, s: &mut AppState, app: &slint::android::AndroidApp, action_idx: usize) {
    if s.selected_all_app < 0 { return; }
    let catalog = win.get_all_apps_list();
    let Some(item) = catalog.row_data(s.selected_all_app as usize) else { return; };
    let actions = win.get_all_app_actions();
    let Some(act) = actions.row_data(action_idx) else { return; };
    let pkg = item.pkg.to_string();

    match act.id.as_str() {
        "launch" => {
            s.all_apps_open = false;
            s.all_apps_action_open = false;
            if pkg == "android.settings.SETTINGS" || pkg == "settings" {
                s.settings_open = true;
                s.settings_detail = false;
                s.in_appearance_panel = false;
                s.selected_setting = 0;
            } else {
                launch_package(app, &pkg);
            }
        }
        "toggle_dock" => {
            if let Some(pos) = s.dock_pkgs.iter().position(|p| p == &pkg) {
                if s.dock_pkgs.len() > 1 {
                    s.dock_pkgs.remove(pos);
                    if s.selected_app >= s.dock_pkgs.len() {
                        s.selected_app = s.dock_pkgs.len().saturating_sub(1);
                    }
                }
            } else {
                s.dock_pkgs.push(pkg);
            }
            update_dock_and_all_apps(win, s);
            s.all_apps_action_open = false;
        }
        "dock_order" => {
            s.all_apps_action_open = false;
        }
        "toggle_hide" => {
            if let Some(h_pos) = s.hidden_pkgs.iter().position(|p| p == &pkg) {
                s.hidden_pkgs.remove(h_pos);
                s.all_apps_action_open = false;
                update_dock_and_all_apps(win, s);
            } else {
                let in_dock = s.dock_pkgs.iter().any(|p| p == &pkg);
                if in_dock && s.dock_pkgs.len() <= 1 {
                    s.all_apps_action_open = false;
                    return;
                }
                s.hidden_pkgs.push(pkg.clone());
                s.dock_pkgs.retain(|p| p != &pkg);
                s.all_apps_action_open = false;
                update_dock_and_all_apps(win, s);
            }
        }
        "app_info" => {
            launch_app_info(app, &pkg);
        }
        "uninstall" => {
            s.pending_uninstall_pkg = Some(pkg.clone());
            s.all_apps_action_open = false;
            launch_app_uninstall(app, &pkg);
        }
        _ => {}
    }
}

#[cfg(target_os = "android")]
fn launch_tv_input(app: &slint::android::AndroidApp, input_id: &str) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let mut target_id = String::new();
        let target_lower = input_id.to_lowercase();
        let tv_input_service = match env.new_string("tv_input") {
            Ok(s) => s,
            Err(_) => return,
        };
        if let Ok(manager_val) = env.call_method(&activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[(&tv_input_service).into()]) {
            if let Ok(manager_obj) = manager_val.l() {
                if !manager_obj.as_raw().is_null() {
                    if let Ok(list_val) = env.call_method(&manager_obj, "getTvInputList", "()Ljava/util/List;", &[]) {
                        if let Ok(list_obj) = list_val.l() {
                            if !list_obj.as_raw().is_null() {
                                if let Ok(size_val) = env.call_method(&list_obj, "size", "()I", &[]) {
                                    let size = size_val.i().unwrap_or(0);

                                    struct InputInfoItem {
                                        id: String,
                                        parent_id: String,
                                        label: String,
                                    }
                                    let mut inputs: Vec<InputInfoItem> = Vec::new();

                                    for i in 0..size {
                                        if let Ok(item_val) = env.call_method(&list_obj, "get", "(I)Ljava/lang/Object;", &[i.into()]) {
                                            if let Ok(item_obj) = item_val.l() {
                                                if let Ok(is_pt) = env.call_method(&item_obj, "isPassthroughInput", "()Z", &[]) {
                                                    if is_pt.z().unwrap_or(false) {
                                                        let id_rust = if let Ok(id_val) = env.call_method(&item_obj, "getId", "()Ljava/lang/String;", &[]) {
                                                            if let Ok(id_obj) = id_val.l() {
                                                                if !id_obj.as_raw().is_null() {
                                                                    env.get_string(&jni::objects::JString::from(id_obj)).map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
                                                                } else { String::new() }
                                                            } else { String::new() }
                                                        } else { String::new() };

                                                        let parent_rust = if let Ok(p_val) = env.call_method(&item_obj, "getParentId", "()Ljava/lang/String;", &[]) {
                                                            if let Ok(p_obj) = p_val.l() {
                                                                if !p_obj.as_raw().is_null() {
                                                                    env.get_string(&jni::objects::JString::from(p_obj)).map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
                                                                } else { String::new() }
                                                            } else { String::new() }
                                                        } else { String::new() };

                                                        let label_rust = if let Ok(l_val) = env.call_method(&item_obj, "loadLabel", "(Landroid/content/Context;)Ljava/lang/CharSequence;", &[(&activity).into()]) {
                                                            if let Ok(l_obj) = l_val.l() {
                                                                if !l_obj.as_raw().is_null() {
                                                                    if let Ok(str_val) = env.call_method(&l_obj, "toString", "()Ljava/lang/String;", &[]) {
                                                                        if let Ok(str_obj) = str_val.l() {
                                                                            if !str_obj.as_raw().is_null() {
                                                                                env.get_string(&jni::objects::JString::from(str_obj)).map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
                                                                            } else { String::new() }
                                                                        } else { String::new() }
                                                                    } else { String::new() }
                                                                } else { String::new() }
                                                            } else { String::new() }
                                                        } else { String::new() };

                                                        log::info!("TV input candidate: id='{}', parent='{}', label='{}'", id_rust, parent_rust, label_rust);
                                                        inputs.push(InputInfoItem {
                                                            id: id_rust,
                                                            parent_id: parent_rust,
                                                            label: label_rust,
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    let is_hdmi1 = target_lower == "hdmi1" || target_lower == "hw1" || target_lower == "hdmi 1";
                                    let is_hdmi2 = target_lower == "hdmi2" || target_lower == "hw2" || target_lower == "hdmi 2";
                                    let is_hdmi3 = target_lower == "hdmi3" || target_lower == "hw3" || target_lower == "hdmi 3";
                                    let is_av = target_lower == "av" || target_lower == "composite";

                                    let mut matched_parent_id = String::new();
                                    for item in &inputs {
                                        let lbl = item.label.to_lowercase();
                                        let id = item.id.to_lowercase();
                                        if is_hdmi1 {
                                            if lbl.contains("hdmi 1") || lbl == "hdmi1" || id.ends_with("/hw15") || id.ends_with("/hw1") || id.ends_with("/hdmi1") || id.contains("port1") || id.contains("port_1") {
                                                matched_parent_id = item.id.clone();
                                                break;
                                            }
                                        } else if is_hdmi2 {
                                            if lbl.contains("hdmi 2") || lbl == "hdmi2" || id.ends_with("/hw16") || id.ends_with("/hw2") || id.ends_with("/hdmi2") || id.contains("port2") || id.contains("port_2") {
                                                matched_parent_id = item.id.clone();
                                                break;
                                            }
                                        } else if is_hdmi3 {
                                            if lbl.contains("hdmi 3") || lbl == "hdmi3" || id.ends_with("/hw17") || id.ends_with("/hdmi3") || id.contains("port3") || id.contains("port_3") {
                                                matched_parent_id = item.id.clone();
                                                break;
                                            }
                                        } else if is_av {
                                            if lbl.contains("av") || lbl.contains("composite") || id.ends_with("/hw3") || id.contains("composite") {
                                                matched_parent_id = item.id.clone();
                                                break;
                                            }
                                        }
                                    }

                                    if !matched_parent_id.is_empty() {
                                        target_id = matched_parent_id.clone();
                                        for item in &inputs {
                                            if item.parent_id == matched_parent_id {
                                                log::info!("Matched CEC child device for port {}: {}", matched_parent_id, item.id);
                                                target_id = item.id.clone();
                                                break;
                                            }
                                        }
                                    } else if is_hdmi1 {
                                        for item in &inputs {
                                            if item.id.to_lowercase().contains("hdmi100004") || item.label.to_lowercase().contains("mac") {
                                                target_id = item.id.clone();
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if target_id.is_empty() {
            target_id = input_id.to_string();
        }

        let action = match env.new_string("android.intent.action.VIEW") {
            Ok(s) => s,
            Err(_) => return,
        };
        let intent_class = match env.find_class("android/content/Intent") {
            Ok(c) => c,
            Err(_) => return,
        };
        let intent = match env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action).into()]) {
            Ok(obj) => obj,
            Err(_) => return,
        };

        let uri_class = match env.find_class("android/net/Uri") {
            Ok(c) => c,
            Err(_) => return,
        };
        let target_jstring = match env.new_string(&target_id) {
            Ok(s) => s,
            Err(_) => return,
        };
        let encoded_val = match env.call_static_method(&uri_class, "encode", "(Ljava/lang/String;)Ljava/lang/String;", &[(&target_jstring).into()]) {
            Ok(v) => match v.l() {
                Ok(s) => s,
                Err(_) => return,
            },
            Err(_) => return,
        };
        let encoded_jstring = jni::objects::JString::from(encoded_val);
        let encoded_str = match env.get_string(&encoded_jstring) {
            Ok(s) => s.to_string_lossy().to_string(),
            Err(_) => target_id.clone(),
        };

        let uri_str = format!("content://android.media.tv/passthrough/{}", encoded_str);
        let uri_jstring = match env.new_string(&uri_str) {
            Ok(s) => s,
            Err(_) => return,
        };
        let uri_obj = match env.call_static_method(&uri_class, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&uri_jstring).into()]) {
            Ok(v) => match v.l() {
                Ok(u) => u,
                Err(_) => return,
            },
            Err(_) => return,
        };

        let _ = env.call_method(&intent, "setData", "(Landroid/net/Uri;)Landroid/content/Intent;", &[(&uri_obj).into()]);
        let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);

        let pm = match env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            Ok(val) => match val.l() {
                Ok(obj) => obj,
                Err(_) => return,
            },
            Err(_) => return,
        };
        let resolved = match env.call_method(&intent, "resolveActivity", "(Landroid/content/pm/PackageManager;)Landroid/content/ComponentName;", &[(&pm).into()]) {
            Ok(val) => match val.l() {
                Ok(obj) => !obj.as_raw().is_null(),
                Err(_) => false,
            },
            Err(_) => false,
        };

        if resolved {
            log::info!("Launching TV passthrough HDMI input: {} (id: {})", input_id, target_id);
            let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent).into()]);
        } else {
            log::warn!("No TV passthrough receiver found for input: {} - falling back to settings", input_id);
            launch_settings_env(&mut env, &activity);
        }
    }
}

#[cfg(target_os = "android")]
fn launch_settings(app: &slint::android::AndroidApp) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let pm = match env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            Ok(val) => match val.l() {
                Ok(obj) => obj,
                Err(_) => return,
            },
            Err(_) => return,
        };

        // 1. Try Leanback Android TV settings first
        let tv_settings_pkg = match env.new_string("com.android.tv.settings") {
            Ok(s) => s,
            Err(_) => return,
        };
        let mut intent = match env.call_method(&pm, "getLeanbackLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&tv_settings_pkg).into()]) {
            Ok(val) => match val.l() {
                Ok(obj) => if !obj.as_raw().is_null() { Some(obj) } else { None },
                Err(_) => None,
            },
            Err(_) => None,
        };

        // 2. Fallback to standard android.settings.SETTINGS action
        if intent.is_none() {
            let action = match env.new_string("android.settings.SETTINGS") {
                Ok(s) => s,
                Err(_) => return,
            };
            let intent_class = match env.find_class("android/content/Intent") {
                Ok(c) => c,
                Err(_) => return,
            };
            intent = match env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action).into()]) {
                Ok(obj) => Some(obj),
                Err(_) => None,
            };
        }

        if let Some(intent_obj) = intent {
            let _ = env.call_method(&intent_obj, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);
            log::info!("Launching Android TV System Settings");
            let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent_obj).into()]);
        }
    }
}

#[cfg(target_os = "android")]
fn launch_home(app: &slint::android::AndroidApp) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let vm = match jni::JavaVM::from_raw(vm_ptr) {
            Ok(v) => v,
            Err(_) => return,
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let action = match env.new_string("android.intent.action.MAIN") {
            Ok(s) => s,
            Err(_) => return,
        };
        let intent_class = match env.find_class("android/content/Intent") {
            Ok(c) => c,
            Err(_) => return,
        };
        let intent = match env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action).into()]) {
            Ok(obj) => obj,
            Err(_) => return,
        };
        let category = match env.new_string("android.intent.category.HOME") {
            Ok(s) => s,
            Err(_) => return,
        };
        let _ = env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&category).into()]);
        let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);
        log::info!("Launching TV Home chooser");
        let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent).into()]);
    }
}

#[cfg(target_os = "android")]
fn launch_package_uri_action(app: &slint::android::AndroidApp, action_name: &str, package: &str) {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return; }
        let Ok(vm) = jni::JavaVM::from_raw(vm_ptr) else { return; };
        let Ok(mut env) = vm.attach_current_thread() else { return; };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);

        let Ok(action) = env.new_string(action_name) else { return; };
        let Ok(intent_class) = env.find_class("android/content/Intent") else { return; };
        let Ok(intent) = env.new_object(&intent_class, "(Ljava/lang/String;)V", &[(&action).into()]) else { return; };

        let Ok(uri_class) = env.find_class("android/net/Uri") else { return; };
        let Ok(uri_jstr) = env.new_string(format!("package:{}", package)) else { return; };
        let Ok(uri_val) = env.call_static_method(&uri_class, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&uri_jstr).into()]) else { return; };
        let Ok(uri_obj) = uri_val.l() else { return; };

        let _ = env.call_method(&intent, "setData", "(Landroid/net/Uri;)Landroid/content/Intent;", &[(&uri_obj).into()]);
        let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[0x10000000i32.into()]);

        if let Ok(pm_val) = env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
            if let Ok(pm) = pm_val.l() {
                let resolved = env.call_method(&intent, "resolveActivity", "(Landroid/content/pm/PackageManager;)Landroid/content/ComponentName;", &[(&pm).into()])
                    .ok()
                    .and_then(|v| v.l().ok())
                    .map(|o| !o.as_raw().is_null())
                    .unwrap_or(false);
                if resolved {
                    let _ = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[(&intent).into()]);
                }
            }
        }
        let _ = env.exception_clear();
    }
}

#[cfg(target_os = "android")]
fn launch_app_info(app: &slint::android::AndroidApp, package: &str) {
    if package == "android.settings.SETTINGS" || package == "settings" {
        launch_settings(app);
    } else {
        launch_package_uri_action(app, "android.settings.APPLICATION_DETAILS_SETTINGS", package);
    }
}

#[cfg(target_os = "android")]
fn launch_app_uninstall(app: &slint::android::AndroidApp, package: &str) {
    if package == "android.settings.SETTINGS" || package == "settings" { return; }
    launch_package_uri_action(app, "android.intent.action.DELETE", package);
}

#[cfg(target_os = "android")]
fn is_package_installed(app: &slint::android::AndroidApp, package: &str) -> bool {
    unsafe {
        let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
        if vm_ptr.is_null() { return true; }
        let Ok(vm) = jni::JavaVM::from_raw(vm_ptr) else { return true; };
        let Ok(mut env) = vm.attach_current_thread() else { return true; };
        let activity = jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let Ok(pm_val) = env.call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) else { return true; };
        let Ok(pm) = pm_val.l() else { return true; };
        let Ok(pkg_jstr) = env.new_string(package) else { return true; };
        match env.call_method(&pm, "getPackageInfo", "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;", &[(&pkg_jstr).into(), 0i32.into()]) {
            Ok(v) => v.l().map(|o| !o.as_raw().is_null()).unwrap_or(false),
            Err(_) => {
                let _ = env.exception_clear();
                false
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
fn launch_package(_app: &slint::android::AndroidApp, package: &str) {
    println!("Mock launch package: {}", package);
}

#[cfg(not(target_os = "android"))]
fn launch_app_info(_app: &slint::android::AndroidApp, package: &str) {
    println!("Mock app info: {}", package);
}

#[cfg(not(target_os = "android"))]
fn launch_app_uninstall(_app: &slint::android::AndroidApp, package: &str) {
    println!("Mock uninstall: {}", package);
}

#[cfg(not(target_os = "android"))]
fn is_package_installed(_app: &slint::android::AndroidApp, _package: &str) -> bool {
    true
}

#[cfg(not(target_os = "android"))]
fn launch_tv_input(_app: &slint::android::AndroidApp, input_id: &str) {
    println!("Mock launch TV input: {}", input_id);
}

#[cfg(not(target_os = "android"))]
fn launch_settings(_app: &slint::android::AndroidApp) {
    println!("Mock launch settings");
}

#[cfg(not(target_os = "android"))]
fn launch_home(_app: &slint::android::AndroidApp) {
    println!("Mock launch home");
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("CleanFrameNative"),
    );
    log::info!("CleanFrame Native Rust starting on Android TV (4K Ultra HD mode enabled)...");

    let display_info = display4k::configure_4k_display(&app);

    disable_soft_keyboard(&app);
    slint::android::init(app.clone()).expect("Failed to initialize Slint on Android");

    let main_window = MainWindow::new().expect("Failed to create MainWindow");
    disable_soft_keyboard(&app);
    display4k::enforce_4k_surface(&app, main_window.window(), &display_info);
    let installed_icon_packs: Vec<(String, String)> = Vec::new();

    let mut stock_vector_icons = std::collections::HashMap::new();
    let mut initial_master_apps = Vec::new();
    let init_all = main_window.get_all_apps_list();
    for i in 0..init_all.row_count() {
        if let Some(item) = init_all.row_data(i) {
            stock_vector_icons.insert(item.pkg.to_string(), item.icon.clone());
            initial_master_apps.push(item);
        }
    }
    let mut initial_dock_pkgs = Vec::new();
    let init_dock = main_window.get_apps();
    for i in 0..init_dock.row_count() {
        if let Some(item) = init_dock.row_data(i) {
            initial_dock_pkgs.push(item.pkg.to_string());
        }
    }

    let state = Rc::new(RefCell::new(AppState {
        active_zone: "apps",
        selected_app: 3, // Default to Prime Video
        selected_input: 0,
        selected_util: 0,
        selected_setting: 0,
        selected_detail_option: 0,
        settings_open: false,
        settings_detail: false,
        current_group: "dock_nav",
        wallpaper_idx: 2, // Forest mist (1080p-friendly, no fine-line aliasing)
        refraction: 1.00, // DEFAULT: 1.00 (liquid-rust demo exact default)
        appearance_preset: "Clear", // DEFAULT: Clear (Apple kit Clear glass)
        transparency: 0.00, // DEFAULT: 0.00 Clear
        dark_mode: true,
        increase_contrast: false,
        reduce_motion: false,
        reduce_transparency: false,
        physics: true,
        liquid_merge: true,
        in_appearance_panel: false,
        appearance_focus_index: 3, // Focus on Refraction Slider!
        blur_level: 1,
        layout_mode: "Dock",
        typography: "Geist",
        material: "Clear",
        focus_style: "Glass Plate",
        icon_pack: "CleanFrame default".to_string(),
        installed_icon_packs,
        stock_vector_icons,
        icon_pack_mappings: std::cell::RefCell::new(std::collections::HashMap::new()),
        app_icon_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        art_mode: false,
        art_saved_notice: false,
        now_playing_visible: false,
        now_playing_title: "CleanFrame Ambient".to_string(),
        now_playing_artist: "The Frame Audio".to_string(),
        now_playing_playing: false,
        all_apps_open: false,
        selected_all_app: 0,
        all_apps_action_open: false,
        selected_all_app_action: 0,
        master_apps: initial_master_apps,
        dock_pkgs: initial_dock_pkgs,
        hidden_pkgs: Vec::new(),
        show_hidden_apps: false,
        pending_uninstall_pkg: None,
        detail_back_text: "‹ Settings",
        wallpaper_source: "Built-in",
        wallpaper_category: "Nature & Mist",
        auto_switch_secs: 0,
        last_switch_epoch: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
        live_fetch_seq: 0,
        last_live_timestamp: String::new(),
        max_ui_w: display_info.width.max(1920) as u32,
        max_ui_h: display_info.height.max(1080) as u32,
        app: Some(app.clone()),
        builtin_wallpaper_image: slint::Image::default(),
        live_wallpaper_image: slint::Image::default(),
        live_preview_image: slint::Image::default(),
        live_title: String::new(),
        live_credit: String::new(),
        fetched_items: Vec::new(),
        selected_fetched_id: String::new(),
        fetched_catalog_ts: String::new(),
        fetched_batch_source: String::new(),
        fetched_batch_category: String::new(),
        is_fetching_batch: false,
        is_fetching_full: false,
        fetched_thumbs: std::cell::RefCell::new(std::collections::HashMap::new()),
        cached_preview_key: std::cell::RefCell::new(String::new()),
        data_dir: app.internal_data_path(),
        saved_prefs_sig: std::cell::RefCell::new(String::new()),
        cached_builtin_idx: std::cell::RefCell::new(None),
        cached_live_ts: std::cell::RefCell::new(String::new()),
        cached_settings_sig: std::cell::RefCell::new(String::new()),
        cached_detail_sig: std::cell::RefCell::new(String::new()),
        cached_detail_layout: std::cell::RefCell::new(None),
        detail_scroll_y: std::cell::Cell::new(0.0),
        base_blur_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        dock_frost_cache: std::cell::RefCell::new(None),
        focus_lens_cache: std::cell::RefCell::new(None),
    }));

    load_prefs_and_restore(&main_window, &app, &mut state.borrow_mut());

    // Extract installed TV apps off the UI thread right after Frame 1 and merge into master_apps!
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app.clone();
        main_window.on_apps_catalog_loaded(move || {
            let extracted_opt = PENDING_BG_APPS.lock().ok().and_then(|mut g| g.take());
            let Some(extracted) = extracted_opt else { return; };
            let mut s = state_clone.borrow_mut();
            let fallback_icon = s.master_apps.first().map(|i| i.icon.clone()).unwrap_or_default();
            for (pkg, label, rgba_opt) in extracted {
                if !s.master_apps.iter().any(|item| item.pkg.as_str() == pkg.as_str()) {
                    let mut h: u32 = 0;
                    for b in pkg.bytes() { h = h.wrapping_mul(31).wrapping_add(b as u32); }
                    let brand_color = slint::Color::from_rgb_u8(
                        ((h & 0xFF) % 180 + 75) as u8,
                        (((h >> 8) & 0xFF) % 180 + 75) as u8,
                        (((h >> 16) & 0xFF) % 180 + 75) as u8,
                    );
                    let (is_vec, icon) = match rgba_opt {
                        Some((px, sz)) => (false, blur::pixels_to_image(&px, sz, sz)),
                        None => (true, fallback_icon.clone()),
                    };
                    s.master_apps.push(AppItem {
                        id: pkg.clone().into(),
                        name: label.into(),
                        pkg: pkg.into(),
                        icon,
                        brand_color,
                        in_dock: false,
                        is_vector: is_vec,
                        is_hidden: false,
                    });
                }
            }
            if let Some(win) = window_weak.upgrade() {
                if s.icon_pack != "CleanFrame default" && s.icon_pack != "Full Color" {
                    apply_icon_pack_to_models(&win, &mut s, &app_ref);
                } else {
                    update_dock_and_all_apps(&win, &mut s);
                }
                sync_ui(&win, &s);
            }
        });
    }

    {
        let bg_app = app.clone();
        let bg_window_weak = main_window.as_weak();
        let mut existing_pkgs = std::collections::HashSet::new();
        for item in &state.borrow().master_apps {
            existing_pkgs.insert(item.pkg.to_string());
        }
        std::thread::spawn(move || {
            let installed = query_installed_apps(&bg_app);
            let mut extracted: Vec<(String, String, Option<(Vec<u8>, u32)>)> = Vec::new();
            for (pkg, label) in installed {
                if !existing_pkgs.contains(&pkg) {
                    existing_pkgs.insert(pkg.clone());
                    let rgba = load_app_icon_rgba(&bg_app, &pkg, &pkg, &label, None, None);
                    extracted.push((pkg, label, rgba));
                }
            }
            if let Ok(mut guard) = PENDING_BG_APPS.lock() {
                *guard = Some(extracted);
            }
            let _ = bg_window_weak.upgrade_in_event_loop(move |win| {
                win.invoke_apps_catalog_loaded();
            });
        });
    }

    let now_init = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let init_h = {
        let h = ((now_init / 3600) + 5) % 12;
        if h == 0 { 12 } else { h }
    };
    let init_m = ((now_init + 1800) / 60) % 60;
    main_window.set_clock_text(format!("{}:{:02}", init_h, init_m).into());

    let (clean_frost, dock_frost) = state.borrow().get_frost_images(6);
    main_window.set_dynamic_frost_image(clean_frost);
    main_window.set_dock_frost_image(dock_frost);
    let (dock_lens, list_lens, round_lens) = state.borrow().get_focus_lens_images();
    main_window.set_focus_lens_image(dock_lens);
    main_window.set_focus_list_lens_image(list_lens);
    main_window.set_round_focus_lens_image(round_lens);
    main_window.set_now_playing_visible(false);
    sync_ui(&main_window, &state.borrow());

    let app_handle = Rc::new(app);

    // Live Clock Timer (Every 5 seconds)
    let clock_timer = slint::Timer::default();
    {
        let window_weak = main_window.as_weak();
        clock_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(5),
            move || {
                if let Some(win) = window_weak.upgrade() {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    // Local TV time display (12-hr format)
                    let hours = ((now / 3600) + 5) % 12;
                    let display_hours = if hours == 0 { 12 } else { hours };
                    let minutes = ((now + 1800) / 60) % 60;
                    win.set_clock_text(format!("{}:{:02}", display_hours, minutes).into());
                }
            },
        );
    }

    // Live Wallpaper Catalog & Full-4K Poll Timer (Every 1 second)
    let live_wp_timer = slint::Timer::default();
    {
        let window_weak = main_window.as_weak();
        let state_ref = state.clone();
        let app_ref = app_handle.clone();
        let mut failed_live_ts = String::new();
        live_wp_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(500),
            move || {
                let mut need_sync = false;
                let now_secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                {
                    let mut s = state_ref.borrow_mut();
                    if s.auto_switch_secs > 0 && now_secs >= s.last_switch_epoch.saturating_add(s.auto_switch_secs) {
                        s.last_switch_epoch = now_secs;
                        if s.wallpaper_source != "Built-in" {
                            if !s.fetched_items.is_empty() {
                                let cur = s
                                    .fetched_items
                                    .iter()
                                    .position(|x| x.id == s.selected_fetched_id)
                                    .unwrap_or(0);
                                let nxt = (cur + 1) % s.fetched_items.len();
                                apply_fetched_wallpaper(&mut s, &app_ref, nxt);
                                need_sync = true;
                            } else if !s.is_fetching_batch {
                                s.live_fetch_seq = s.live_fetch_seq.wrapping_add(1).max(1);
                                s.is_fetching_batch = true;
                                trigger_wallpaper_batch_fetch(
                                    &app_ref,
                                    s.wallpaper_source,
                                    s.live_fetch_seq,
                                    s.wallpaper_category,
                                    true,
                                );
                                need_sync = true;
                            }
                        } else {
                            s.wallpaper_idx = (s.wallpaper_idx + 1) % WALLPAPERS.len();
                            save_art_wallpaper_for_dream(&app_ref, s.wallpaper_idx);
                            need_sync = true;
                        }
                    }
                }

                // Prune app automatically if Android native Uninstall dialog completed
                let pending_pkg_opt = state_ref.borrow().pending_uninstall_pkg.clone();
                if let Some(pending_pkg) = pending_pkg_opt {
                    if !is_package_installed(&app_ref, &pending_pkg) {
                        let mut s = state_ref.borrow_mut();
                        s.pending_uninstall_pkg = None;
                        s.master_apps.retain(|item| item.pkg.as_str() != pending_pkg.as_str());
                        s.dock_pkgs.retain(|p| p != &pending_pkg);
                        s.hidden_pkgs.retain(|p| p != &pending_pkg);
                        if let Some(win) = window_weak.upgrade() {
                            update_dock_and_all_apps(&win, &mut s);
                        }
                        need_sync = true;
                    }
                }

                {
                    let mut s = state_ref.borrow_mut();
                    if reload_fetched_catalog_if_changed(&mut s) {
                        if s.current_group == "fetched_wp" {
                            let max_opt = if s.fetched_items.is_empty() && s.is_fetching_batch {
                                6
                            } else {
                                s.fetched_items.len() as i32
                            };
                            if s.selected_detail_option > max_opt {
                                s.selected_detail_option = max_opt;
                            }
                        }
                        need_sync = true;
                    }
                    if !s.fetched_items.is_empty()
                        && (s.is_fetching_batch
                            || (s.settings_open && s.settings_detail && s.current_group == "fetched_wp"))
                    {
                        if poll_new_fetched_thumbs(Some(&app_ref), &s) {
                            need_sync = true;
                        }
                    }
                }

                if let Some(dir) = app_ref.internal_data_path() {
                    let meta_path = dir.join("live_meta.txt");
                    if let Ok(meta_str) = std::fs::read_to_string(&meta_path) {
                        let lines: Vec<&str> = meta_str.lines().collect();
                        if lines.len() >= 3 {
                            let ts = lines[2].trim();
                            let meta_id = lines.get(3).map(|x| x.trim()).unwrap_or("");
                            let (already_loaded, already_cached_4k) = {
                                let s = state_ref.borrow();
                                (
                                    ts.is_empty() || s.last_live_timestamp == ts,
                                    !meta_id.is_empty()
                                        && s.selected_fetched_id == meta_id
                                        && s.last_live_timestamp == format!("cached_{}", meta_id),
                                )
                            };
                            if !already_loaded && already_cached_4k {
                                let mut s = state_ref.borrow_mut();
                                s.last_live_timestamp = ts.to_string();
                                s.is_fetching_full = false;
                                *s.cached_live_ts.borrow_mut() = ts.to_string();
                            } else if !already_loaded && failed_live_ts != ts {
                                let img_path = dir.join("live_wallpaper.jpg");
                                let (max_w, max_h) = {
                                    let s = state_ref.borrow();
                                    (s.max_ui_w, s.max_ui_h)
                                };
                                if let Some((main_img, preview_img)) = decode_live_wallpapers(&app_ref, &img_path, max_w, max_h) {
                                    failed_live_ts.clear();
                                    let mut s = state_ref.borrow_mut();
                                    s.last_live_timestamp = ts.to_string();
                                    s.live_title = lines[0].trim().to_string();
                                    s.live_credit = lines[1].trim().to_string();
                                    if !meta_id.is_empty() {
                                        s.selected_fetched_id = meta_id.to_string();
                                    }
                                    s.is_fetching_full = false;
                                    s.live_wallpaper_image = main_img;
                                    s.live_preview_image = preview_img;
                                    s.dock_frost_cache.borrow_mut().take();
                                    s.cached_preview_key.borrow_mut().clear();
                                    need_sync = true;
                                } else {
                                    failed_live_ts = ts.to_string();
                                }
                            }
                        }
                    }
                }

                if need_sync {
                    if let Some(win) = window_weak.upgrade() {
                        sync_ui(&win, &state_ref.borrow());
                    }
                }
            },
        );
    }

    // 4K Surface Verification Timer (Every 500ms)
    let surface_timer = slint::Timer::default();
    {
        let window_weak = main_window.as_weak();
        let app_handle_timer = app_handle.clone();
        let disp_info = display_info;
        surface_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(500),
            move || {
                if let Some(win) = window_weak.upgrade() {
                    display4k::enforce_4k_surface(&app_handle_timer, win.window(), &disp_info);
                }
            },
        );
    }

    // KEY UP
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_key_up(move || {
            let mut s = state_clone.borrow_mut();
            if s.art_mode {
                s.art_mode = false;
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    if s.selected_all_app_action > 0 {
                        s.selected_all_app_action -= 1;
                    }
                } else if s.selected_all_app >= 4 {
                    s.selected_all_app -= 4;
                } else if s.selected_all_app >= 0 && (!s.hidden_pkgs.is_empty() || s.show_hidden_apps) {
                    s.selected_all_app = -1;
                }
            } else if s.settings_open {
                if s.settings_detail {
                    if s.current_group == "fetched_wp" {
                        match s.selected_detail_option {
                            1 | 2 => s.selected_detail_option = 0,
                            opt if opt > 2 => s.selected_detail_option -= 2,
                            0 => s.selected_detail_option = -1,
                            _ => {}
                        }
                    } else if s.selected_detail_option > -1 {
                        s.selected_detail_option -= 1;
                    }
                } else if s.selected_setting > 0 {
                    s.selected_setting -= 1;
                }
            } else if s.layout_mode == "Dock" {
                if s.active_zone == "apps" {
                    if s.now_playing_visible {
                        s.active_zone = "media";
                    } else {
                        s.active_zone = "inputs";
                        s.selected_input = 0;
                    }
                } else if s.active_zone == "media" {
                    s.active_zone = "inputs";
                    s.selected_input = 0;
                }
            } else {
                // List Mode
                if s.active_zone == "apps" {
                    if s.selected_app > 0 {
                        s.selected_app -= 1;
                    }
                } else if s.active_zone == "util" {
                    if s.selected_util > 0 {
                        s.selected_util -= 1;
                    } else {
                        s.active_zone = "inputs";
                        s.selected_input = 0;
                    }
                } else if s.active_zone == "inputs" {
                    s.active_zone = "media";
                }
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // KEY DOWN
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_key_down(move || {
            let mut s = state_clone.borrow_mut();
            let total_all_apps = window_weak.upgrade().map(|w| w.get_all_apps_list().row_count()).unwrap_or(16);
            if s.art_mode {
                s.art_mode = false;
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    let act_cnt = window_weak.upgrade().map(|w| w.get_all_app_actions().row_count()).unwrap_or(2);
                    if s.selected_all_app_action + 1 < act_cnt {
                        s.selected_all_app_action += 1;
                    }
                } else if s.selected_all_app == -1 {
                    if total_all_apps > 0 {
                        s.selected_all_app = 0;
                    }
                } else if s.selected_all_app + 4 < total_all_apps as i32 {
                    s.selected_all_app += 4;
                }
            } else if s.settings_open {
                if s.settings_detail {
                    let max_opt = get_detail_options_len(&s) as i32 - 1;
                    if s.current_group == "fetched_wp" {
                        match s.selected_detail_option {
                            -1 => s.selected_detail_option = 0,
                            0 if max_opt >= 1 => s.selected_detail_option = 1,
                            opt if opt >= 1 && opt + 2 <= max_opt => s.selected_detail_option += 2,
                            _ => {}
                        }
                    } else if s.selected_detail_option < max_opt {
                        s.selected_detail_option += 1;
                    }
                } else if s.selected_setting < 3 {
                    s.selected_setting += 1;
                }
            } else if s.layout_mode == "Dock" {
                if s.active_zone == "util" || s.active_zone == "inputs" {
                    if s.now_playing_visible {
                        s.active_zone = "media";
                    } else {
                        s.active_zone = "apps";
                    }
                } else if s.active_zone == "media" {
                    s.active_zone = "apps";
                }
            } else {
                // List Mode
                if s.active_zone == "apps" {
                    if s.selected_app + 1 < s.dock_pkgs.len() {
                        s.selected_app += 1;
                    }
                } else if s.active_zone == "media" {
                    s.active_zone = "inputs";
                    s.selected_input = 0;
                } else if s.active_zone == "inputs" {
                    s.active_zone = "util";
                    s.selected_util = 0;
                } else if s.active_zone == "util" {
                    if s.selected_util + 1 < UTIL_LABELS.len() {
                        s.selected_util += 1;
                    }
                }
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // KEY LEFT
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_key_left(move || {
            let mut s = state_clone.borrow_mut();
            if s.art_mode {
                s.wallpaper_idx = (s.wallpaper_idx + WALLPAPERS.len() - 1) % WALLPAPERS.len();
                s.art_saved_notice = false;
                save_art_wallpaper_for_dream(&app_ref, s.wallpaper_idx);
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    if let Some(win) = window_weak.upgrade() {
                        let is_reorder = win.get_all_app_actions()
                            .row_data(s.selected_all_app_action)
                            .map(|a| a.id == "dock_order")
                            .unwrap_or(false);
                        if is_reorder {
                            step_dock_reorder(&win, &mut s, -1);
                        }
                    }
                } else if s.selected_all_app > 0 && s.selected_all_app % 4 > 0 {
                    s.selected_all_app -= 1;
                }
            } else if s.settings_open {
                if s.settings_detail {
                    let handled = window_weak
                        .upgrade()
                        .map(|w| adjust_detail_setting(&w, &mut s, &app_ref, DetailAdjust::Left))
                        .unwrap_or(false);
                    if !handled {
                        handle_settings_back(&mut s);
                    }
                } else {
                    s.settings_open = false;
                }
            } else if s.layout_mode == "Dock" {
                if s.active_zone == "apps" {
                    if s.selected_app > 0 {
                        s.selected_app -= 1;
                    }
                } else if s.active_zone == "inputs" {
                    if s.selected_input > 0 {
                        s.selected_input -= 1;
                    }
                } else if s.active_zone == "util" {
                    if s.selected_util > 0 {
                        s.selected_util -= 1;
                    } else {
                        s.active_zone = "inputs";
                        s.selected_input = HDMI_IDS.len() - 1;
                    }
                }
            } else {
                // List Mode
                if s.active_zone == "inputs" {
                    if s.selected_input > 0 {
                        s.selected_input -= 1;
                    } else {
                        s.active_zone = "apps";
                    }
                } else if s.active_zone == "util" || s.active_zone == "media" {
                    s.active_zone = "apps";
                }
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // KEY RIGHT
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_key_right(move || {
            let mut s = state_clone.borrow_mut();
            let total_all_apps = window_weak.upgrade().map(|w| w.get_all_apps_list().row_count()).unwrap_or(16);
            if s.art_mode {
                s.wallpaper_idx = (s.wallpaper_idx + 1) % WALLPAPERS.len();
                s.art_saved_notice = false;
                save_art_wallpaper_for_dream(&app_ref, s.wallpaper_idx);
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    if let Some(win) = window_weak.upgrade() {
                        let is_reorder = win.get_all_app_actions()
                            .row_data(s.selected_all_app_action)
                            .map(|a| a.id == "dock_order")
                            .unwrap_or(false);
                        if is_reorder {
                            step_dock_reorder(&win, &mut s, 1);
                        }
                    }
                } else if s.selected_all_app >= 0 && s.selected_all_app + 1 < total_all_apps as i32 && s.selected_all_app % 4 < 3 {
                    s.selected_all_app += 1;
                }
            } else if s.settings_open {
                if s.settings_detail {
                    if let Some(w) = window_weak.upgrade() {
                        adjust_detail_setting(&w, &mut s, &app_ref, DetailAdjust::Right);
                    }
                } else {
                    open_settings_detail(&mut s);
                }
            } else if s.layout_mode == "Dock" {
                if s.active_zone == "apps" {
                    if s.selected_app + 1 < s.dock_pkgs.len() {
                        s.selected_app += 1;
                    }
                } else if s.active_zone == "inputs" {
                    if s.selected_input + 1 < HDMI_IDS.len() {
                        s.selected_input += 1;
                    } else {
                        s.active_zone = "util";
                        s.selected_util = 0;
                    }
                } else if s.active_zone == "util" {
                    if s.selected_util + 1 < UTIL_LABELS.len() {
                        s.selected_util += 1;
                    }
                }
            } else {
                // List Mode
                if s.active_zone == "apps" {
                    let max_list_scroll = s.dock_pkgs.len().saturating_sub(8);
                    let list_scroll = s.selected_app.saturating_sub(4).min(max_list_scroll);
                    let vis_row = s.selected_app.saturating_sub(list_scroll);
                    if vis_row < 5 {
                        s.active_zone = "inputs";
                        s.selected_input = 0;
                    } else {
                        s.active_zone = "util";
                        s.selected_util = if vis_row >= 6 { 2 } else { 0 };
                    }
                } else if s.active_zone == "inputs" {
                    if s.selected_input < 3 {
                        s.selected_input += 1;
                    }
                }
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // KEY OK (Action Trigger)
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_key_ok(move || {
            let mut s = state_clone.borrow_mut();
            if s.art_mode {
                // Save current artwork as permanent home wallpaper!
                s.art_saved_notice = true;
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    let act_idx = s.selected_all_app_action;
                    if let Some(win) = window_weak.upgrade() {
                        execute_all_app_action(&win, &mut s, &app_ref, act_idx);
                    }
                } else if s.selected_all_app == -1 {
                    s.show_hidden_apps = !s.show_hidden_apps;
                    s.selected_all_app = 0;
                    if let Some(win) = window_weak.upgrade() {
                        update_dock_and_all_apps(&win, &mut s);
                    }
                } else if s.selected_all_app >= 0 {
                    // Open Action Modal for currently focused app
                    s.all_apps_action_open = true;
                    s.selected_all_app_action = 0;
                    if let Some(win) = window_weak.upgrade() {
                        rebuild_all_app_actions(&win, &mut s);
                    }
                }
            } else if s.settings_open {
                if s.settings_detail {
                    if s.selected_detail_option == -1 {
                        handle_settings_back(&mut s);
                    } else {
                        if let Some(w) = window_weak.upgrade() { handle_detail_ok(&w, &mut s, &app_ref); }
                    }
                } else {
                    open_settings_detail(&mut s);
                }
            } else if s.active_zone == "apps" {
                if let Some(win) = window_weak.upgrade() {
                    let apps = win.get_apps();
                    if let Some(item) = apps.row_data(s.selected_app) {
                        if item.pkg == "android.settings.SETTINGS" || item.pkg == "settings" || item.id == "settings" {
                            s.settings_open = true;
                            s.settings_detail = false;
                            s.in_appearance_panel = false;
                            s.selected_setting = 0;
                        } else {
                            launch_package(&app_ref, item.pkg.as_str());
                        }
                    }
                }
            } else if s.active_zone == "inputs" {
                let input_id = HDMI_IDS[s.selected_input];
                launch_tv_input(&app_ref, input_id);
            } else if s.active_zone == "util" {
                match s.selected_util {
                    0 => {
                        // Art Mode: Open ambient gallery view
                        s.art_mode = true;
                        s.art_saved_notice = false;
                    }
                    1 => {
                        // All apps: Open All Applications Studio
                        s.all_apps_open = true;
                        s.selected_all_app = 0;
                        s.all_apps_action_open = false;
                    }
                    2 => {
                        // Settings: Open settings overview
                        s.settings_open = true;
                        s.settings_detail = false;
                        s.in_appearance_panel = false;
                        s.selected_setting = 0;
                    }
                    _ => {}
                }
            } else if s.active_zone == "media" {
                s.now_playing_playing = !s.now_playing_playing;
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // KEY BACK
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_key_back(move || {
            let mut s = state_clone.borrow_mut();
            if s.art_mode {
                s.art_mode = false;
            } else if s.all_apps_open {
                if s.all_apps_action_open {
                    s.all_apps_action_open = false;
                } else if s.show_hidden_apps {
                    s.show_hidden_apps = false;
                    s.selected_all_app = 0;
                    if let Some(win) = window_weak.upgrade() {
                        update_dock_and_all_apps(&win, &mut s);
                    }
                } else {
                    s.all_apps_open = false;
                }
            } else if s.settings_open {
                if s.settings_detail {
                    handle_settings_back(&mut s);
                } else {
                    s.settings_open = false;
                }
            } else if s.active_zone != "apps" {
                s.active_zone = "apps";
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // Set Refraction directly (from touch / pointer or slider)
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_set_refraction(move |val| {
            let mut s = state_clone.borrow_mut();
            s.refraction = val.clamp(0.0, 1.0);
            s.dock_frost_cache.borrow_mut().take();
            s.focus_lens_cache.borrow_mut().take();
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // Set Transparency directly
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_set_transparency(move |val| {
            let mut s = state_clone.borrow_mut();
            s.transparency = val.clamp(0.0, 1.0);
            s.focus_lens_cache.borrow_mut().take();
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // Set Appearance Preset directly
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_set_appearance_preset(move |preset| {
            let mut s = state_clone.borrow_mut();
            let p_str = preset.as_str();
            s.appearance_preset = match p_str {
                "Regular" => "Regular",
                "Tinted" => "Tinted",
                _ => "Clear",
            };
            s.material = s.appearance_preset;
            if s.appearance_preset == "Clear" {
                s.transparency = 0.0;
            } else if s.appearance_preset == "Regular" {
                s.transparency = 0.5;
            } else {
                s.transparency = 0.85;
            }
            s.dock_frost_cache.borrow_mut().take();
            s.focus_lens_cache.borrow_mut().take();
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // Toggle Chip directly
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_toggle_chip(move |chip| {
            let mut s = state_clone.borrow_mut();
            match chip.as_str() {
                "dark" => s.dark_mode = !s.dark_mode,
                "contrast" => s.increase_contrast = !s.increase_contrast,
                "reduce_motion" => s.reduce_motion = !s.reduce_motion,
                "reduce_transparency" => s.reduce_transparency = !s.reduce_transparency,
                "physics" => s.physics = !s.physics,
                "liquid_merge" => s.liquid_merge = !s.liquid_merge,
                _ => {}
            }
            s.dock_frost_cache.borrow_mut().take();
            s.focus_lens_cache.borrow_mut().take();
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // DASHBOARD & INTERACTION CLICK HANDLERS
    // 1. App Clicked (Dock or List)
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_app_clicked(move |idx| {
            let mut s = state_clone.borrow_mut();
            let u_idx = idx.max(0) as usize;
            s.active_zone = "apps";
            s.selected_app = u_idx;
            if let Some(win) = window_weak.upgrade() {
                let apps = win.get_apps();
                if let Some(item) = apps.row_data(u_idx) {
                    if item.pkg == "android.settings.SETTINGS" || item.pkg == "settings" || item.id == "settings" {
                        s.settings_open = true;
                        s.settings_detail = false;
                        s.in_appearance_panel = false;
                        s.selected_setting = 0;
                    } else {
                        launch_package(&app_ref, item.pkg.as_str());
                    }
                }
                sync_ui(&win, &s);
            }
        });
    }

    // 2. Utilities Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_util_clicked(move |u_idx| {
            let mut s = state_clone.borrow_mut();
            s.active_zone = "util";
            s.selected_util = u_idx.max(0) as usize;
            match u_idx {
                0 => {
                    s.art_mode = true;
                    s.art_saved_notice = false;
                }
                1 => {
                    s.all_apps_open = true;
                    s.selected_all_app = 0;
                    s.all_apps_action_open = false;
                }
                2 => {
                    s.settings_open = true;
                    s.settings_detail = false;
                    s.in_appearance_panel = false;
                    s.selected_setting = 0;
                }
                _ => {}
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // 3. HDMI Input Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_input_clicked(move |h_idx| {
            let mut s = state_clone.borrow_mut();
            s.active_zone = "inputs";
            s.selected_input = h_idx.max(0) as usize;
            if h_idx >= 0 && (h_idx as usize) < HDMI_IDS.len() {
                let input_id = HDMI_IDS[h_idx as usize];
                launch_tv_input(&app_ref, input_id);
            }
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // 4. Media Player Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_media_clicked(move || {
            let mut s = state_clone.borrow_mut();
            s.active_zone = "media";
            s.now_playing_playing = !s.now_playing_playing;
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // 5. All Apps Item Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_all_app_clicked(move |idx| {
            let mut s = state_clone.borrow_mut();
            s.selected_all_app = idx.max(0);
            s.all_apps_action_open = true;
            s.selected_all_app_action = 0;
            if let Some(win) = window_weak.upgrade() {
                rebuild_all_app_actions(&win, &mut s);
                sync_ui(&win, &s);
            }
        });
    }

    // 6. All Apps Action Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_all_app_action_clicked(move |action_idx| {
            let mut s = state_clone.borrow_mut();
            let a_idx = action_idx.max(0) as usize;
            s.selected_all_app_action = a_idx;
            if let Some(win) = window_weak.upgrade() {
                execute_all_app_action(&win, &mut s, &app_ref, a_idx);
                sync_ui(&win, &s);
            }
        });
    }

    // 6b. Dock Reorder Stepper Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_dock_reorder_step(move |delta| {
            let mut s = state_clone.borrow_mut();
            if let Some(win) = window_weak.upgrade() {
                if let Some(idx) = (0..win.get_all_app_actions().row_count())
                    .find(|&i| win.get_all_app_actions().row_data(i).map(|a| a.id == "dock_order").unwrap_or(false))
                {
                    s.selected_all_app_action = idx;
                }
                step_dock_reorder(&win, &mut s, delta);
                sync_ui(&win, &s);
            }
        });
    }

    // 6c. Hidden Apps Filter Pill Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_toggle_hidden_filter_clicked(move || {
            let mut s = state_clone.borrow_mut();
            s.show_hidden_apps = !s.show_hidden_apps;
            s.selected_all_app = 0;
            if let Some(win) = window_weak.upgrade() {
                update_dock_and_all_apps(&win, &mut s);
                sync_ui(&win, &s);
            }
        });
    }

    // 7. Settings Category Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_setting_category_clicked(move |idx| {
            let mut s = state_clone.borrow_mut();
            s.selected_setting = idx.max(0) as usize;
            open_settings_detail(&mut s);
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // 8. Settings Back Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_settings_back_clicked(move || {
            let mut s = state_clone.borrow_mut();
            handle_settings_back(&mut s);
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // 9. Detail Option Clicked
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_detail_option_clicked(move |opt_idx| {
            let mut s = state_clone.borrow_mut();
            s.selected_detail_option = opt_idx;
            if let Some(w) = window_weak.upgrade() {
                adjust_detail_setting(&w, &mut s, &app_ref, DetailAdjust::Activate);
                sync_ui(&w, &s);
            }
        });
    }

    // 9b. Detail Slider Segment Clicked (Direct Jump)
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        let app_ref = app_handle.clone();
        main_window.on_detail_segment_clicked(move |opt_idx, seg_idx| {
            let mut s = state_clone.borrow_mut();
            s.selected_detail_option = opt_idx;
            if seg_idx >= 0 {
                if let Some(w) = window_weak.upgrade() {
                    adjust_detail_setting(&w, &mut s, &app_ref, DetailAdjust::SetSegment(seg_idx as usize));
                    sync_ui(&w, &s);
                }
            }
        });
    }

    // 10. Art Mode Clicked (Dismiss)
    {
        let window_weak = main_window.as_weak();
        let state_clone = state.clone();
        main_window.on_art_mode_clicked(move || {
            let mut s = state_clone.borrow_mut();
            s.art_mode = false;
            if let Some(win) = window_weak.upgrade() {
                sync_ui(&win, &s);
            }
        });
    }

    // Initial UI synchronization
    {
        let s = state.borrow();
        sync_ui(&main_window, &s);
    }

    main_window.run().expect("Slint window run failed");
}

fn handle_settings_back(s: &mut AppState) {
    match s.current_group {
        "icons" => {
            if s.detail_back_text.contains("Wallpaper") {
                s.current_group = "wallpaper_type";
                s.selected_detail_option = 5;
                s.detail_back_text = "‹ Settings";
            } else {
                s.current_group = "dock_nav";
                s.selected_detail_option = 2;
                s.detail_back_text = "‹ Settings";
            }
        }
        "fetched_wp" => {
            s.current_group = "wallpaper_type";
            s.selected_detail_option = 2;
            s.detail_back_text = "‹ Settings";
        }
        "background" | "typography" => {
            s.current_group = "wallpaper_type";
            s.selected_detail_option = 4;
            s.detail_back_text = "‹ Settings";
        }
        "inputs" | "samsung" | "editor" => {
            s.current_group = "system_inputs";
            s.selected_detail_option = 0;
            s.detail_back_text = "‹ Settings";
        }
        _ => {
            s.settings_detail = false;
        }
    }
}

fn open_settings_detail(s: &mut AppState) {
    s.settings_detail = true;
    s.selected_detail_option = 0;
    match s.selected_setting {
        0 => {
            s.current_group = "dock_nav";
            s.detail_back_text = "‹ Settings";
        }
        1 => {
            s.current_group = "wallpaper_type";
            s.detail_back_text = "‹ Settings";
        }
        2 => {
            s.current_group = "visual_effects";
            s.detail_back_text = "‹ Settings";
        }
        3 => {
            s.current_group = "system_inputs";
            s.detail_back_text = "‹ Settings";
        }
        _ => {
            s.current_group = "dock_nav";
            s.detail_back_text = "‹ Settings";
        }
    }
}

fn get_detail_options_len(s: &AppState) -> usize {
    match s.current_group {
        "dock_nav" => 3,
        "wallpaper_type" => 7,
        "visual_effects" => 3,
        "system_inputs" => 3,
        "background" => WALLPAPERS.len(),
        "fetched_wp" => {
            if s.fetched_items.is_empty() && s.is_fetching_batch {
                7
            } else {
                1 + s.fetched_items.len()
            }
        }
        "typography" => TYPOGRAPHY_FONTS.len(),
        "inputs" => HDMI_IDS.len(),
        "samsung" => 2,
        "editor" => 1,
        "icons" => 3 + s.installed_icon_packs.len() + 1,
        _ => 2,
    }
}

const FOCUS_STYLES: [&str; 3] = ["Glass Plate", "Round", "Minimal Type"];
const LAYOUT_MODES: [&str; 2] = ["Dock", "List"];
const TYPOGRAPHY_FONTS: [&str; 8] = [
    "Geist",
    "Outfit",
    "Space Grotesk",
    "Jost",
    "Newsreader",
    "Fraunces",
    "JetBrains Mono",
    "System Sans",
];
const WP_FEEDS: [&str; 4] = ["Built-in", "Bing Daily", "4K Categories", "Unsplash"];
const WP_CATEGORIES: [(&str, &str); 6] = [
    ("Nature & Mist", "Nature"),
    ("Architecture", "City"),
    ("Space & Night", "Space"),
    ("Ocean & Coast", "Ocean"),
    ("Mountains", "Peaks"),
    ("Minimalist", "Minimal"),
];
const WP_TIMERS: [(u64, &str, &str); 7] = [
    (0, "Off", "Off"),
    (300, "5m", "Every 5 min"),
    (900, "15m", "Every 15 min"),
    (1800, "30m", "Every 30 min"),
    (3600, "1h", "Every 1 hr"),
    (21600, "6h", "Every 6 hr"),
    (86400, "24h", "Every 24 hr"),
];

#[derive(Clone, Copy)]
enum DetailAdjust {
    Left,
    Right,
    Activate,
    SetSegment(usize),
}

fn slider_index(cur: usize, len: usize, mode: DetailAdjust) -> usize {
    if len == 0 {
        return 0;
    }
    match mode {
        DetailAdjust::Left => cur.saturating_sub(1),
        DetailAdjust::Right => (cur + 1).min(len - 1),
        DetailAdjust::Activate => (cur + 1) % len,
        DetailAdjust::SetSegment(i) => i.min(len - 1),
    }
}

fn adjust_detail_setting(
    win: &MainWindow,
    s: &mut AppState,
    app: &slint::android::AndroidApp,
    mode: DetailAdjust,
) -> bool {
    if s.selected_detail_option < 0 {
        if matches!(mode, DetailAdjust::Left) {
            return false;
        }
        if matches!(mode, DetailAdjust::Activate) {
            handle_settings_back(s);
        }
        return true;
    }

    match (s.current_group, s.selected_detail_option) {
        ("dock_nav", 0) => {
            let cur = FOCUS_STYLES.iter().position(|&x| x == s.focus_style).unwrap_or(0);
            s.focus_style = FOCUS_STYLES[slider_index(cur, FOCUS_STYLES.len(), mode)];
            true
        }
        ("dock_nav", 1) => {
            let cur = LAYOUT_MODES.iter().position(|&x| x == s.layout_mode).unwrap_or(0);
            s.layout_mode = LAYOUT_MODES[slider_index(cur, LAYOUT_MODES.len(), mode)];
            true
        }
        ("dock_nav", 2) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if s.installed_icon_packs.is_empty() {
                s.installed_icon_packs = query_installed_icon_packs(app);
            }
            s.current_group = "icons";
            s.selected_detail_option = 0;
            s.detail_back_text = "‹ Dock & Navigation";
            true
        }
        ("icons", opt) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if matches!(mode, DetailAdjust::Right) {
                return true;
            }
            let total_installed = s.installed_icon_packs.len();
            match opt {
                0 => {
                    s.icon_pack = "CleanFrame default".to_string();
                    apply_icon_pack_to_models(win, s, app);
                }
                1 => {
                    s.icon_pack = "Full Color".to_string();
                    apply_icon_pack_to_models(win, s, app);
                }
                2 => {
                    s.icon_pack = "System Default".to_string();
                    apply_icon_pack_to_models(win, s, app);
                }
                idx_opt if idx_opt >= 3 && (idx_opt as usize) < 3 + total_installed => {
                    let idx = idx_opt as usize - 3;
                    s.icon_pack = s.installed_icon_packs[idx].1.clone();
                    apply_icon_pack_to_models(win, s, app);
                }
                _ => {
                    launch_store_search(app, "icon pack");
                }
            }
            true
        }
        ("wallpaper_type", 0) => {
            let cur = WP_FEEDS.iter().position(|&x| x == s.wallpaper_source).unwrap_or(0);
            let nxt = slider_index(cur, WP_FEEDS.len(), mode);
            if nxt != cur {
                s.wallpaper_source = WP_FEEDS[nxt];
                if s.wallpaper_source != "Built-in" {
                    s.live_fetch_seq = 1;
                    s.is_fetching_batch = true;
                    s.last_switch_epoch = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    trigger_wallpaper_batch_fetch(
                        app,
                        s.wallpaper_source,
                        s.live_fetch_seq,
                        s.wallpaper_category,
                        true,
                    );
                }
            }
            true
        }
        ("wallpaper_type", 1) => {
            let cur = WP_CATEGORIES
                .iter()
                .position(|&(full, _)| full == s.wallpaper_category)
                .unwrap_or(0);
            let nxt = if matches!(mode, DetailAdjust::Activate) {
                cur
            } else {
                slider_index(cur, WP_CATEGORIES.len(), mode)
            };
            let should_fetch = nxt != cur || matches!(mode, DetailAdjust::Activate | DetailAdjust::SetSegment(_));
            if should_fetch {
                s.wallpaper_category = WP_CATEGORIES[nxt].0;
                if s.wallpaper_source != "4K Categories" {
                    s.wallpaper_source = "4K Categories";
                }
                s.live_fetch_seq = s.live_fetch_seq.wrapping_add(1).max(1);
                s.is_fetching_batch = true;
                s.last_switch_epoch = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                trigger_wallpaper_batch_fetch(
                    app,
                    s.wallpaper_source,
                    s.live_fetch_seq,
                    s.wallpaper_category,
                    true,
                );
            }
            true
        }
        ("wallpaper_type", 2) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            s.current_group = "fetched_wp";
            s.detail_back_text = "‹ Wallpaper, Icons & Typography";
            if s.fetched_items.is_empty() && !s.is_fetching_batch {
                let src = if s.wallpaper_source == "Built-in" { "4K Categories" } else { s.wallpaper_source };
                s.live_fetch_seq = s.live_fetch_seq.wrapping_add(1).max(1);
                s.is_fetching_batch = true;
                trigger_wallpaper_batch_fetch(app, src, s.live_fetch_seq, s.wallpaper_category, false);
                s.selected_detail_option = 0;
            } else if let Some(pos) = s.fetched_items.iter().position(|x| x.id == s.selected_fetched_id) {
                s.selected_detail_option = (pos + 1) as i32;
            } else if !s.fetched_items.is_empty() {
                s.selected_detail_option = 1;
            } else {
                s.selected_detail_option = 0;
            }
            true
        }
        ("fetched_wp", opt) => {
            let max_opt = get_detail_options_len(s) as i32 - 1;
            if matches!(mode, DetailAdjust::Left) {
                if opt >= 1 && (opt % 2 == 0) {
                    s.selected_detail_option -= 1;
                    return true;
                }
                return false;
            }
            if matches!(mode, DetailAdjust::Right) {
                if opt >= 1 && (opt % 2 == 1) && opt + 1 <= max_opt {
                    s.selected_detail_option += 1;
                }
                return true;
            }
            if opt == 0 {
                if !s.is_fetching_batch {
                    let src = if s.wallpaper_source == "Built-in" {
                        if s.fetched_batch_source.is_empty() { "4K Categories" } else { static_feed_name(&s.fetched_batch_source) }
                    } else {
                        s.wallpaper_source
                    };
                    s.live_fetch_seq = s.live_fetch_seq.wrapping_add(1).max(1);
                    s.is_fetching_batch = true;
                    s.last_switch_epoch = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    trigger_wallpaper_batch_fetch(app, src, s.live_fetch_seq, s.wallpaper_category, false);
                }
            } else if opt >= 1 && ((opt - 1) as usize) < s.fetched_items.len() {
                let idx = (opt - 1) as usize;
                apply_fetched_wallpaper(s, app, idx);
            }
            true
        }
        ("wallpaper_type", 3) => {
            let cur = WP_TIMERS
                .iter()
                .position(|&(secs, _, _)| secs == s.auto_switch_secs)
                .unwrap_or(0);
            let nxt = slider_index(cur, WP_TIMERS.len(), mode);
            if nxt != cur {
                s.auto_switch_secs = WP_TIMERS[nxt].0;
                s.last_switch_epoch = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
            }
            true
        }
        ("wallpaper_type", 4) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            s.current_group = "background";
            s.selected_detail_option = s.wallpaper_idx as i32;
            s.detail_back_text = "‹ Wallpaper, Icons & Typography";
            true
        }
        ("wallpaper_type", 5) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if s.installed_icon_packs.is_empty() {
                s.installed_icon_packs = query_installed_icon_packs(app);
            }
            s.current_group = "icons";
            s.selected_detail_option = 0;
            s.detail_back_text = "‹ Wallpaper, Icons & Typography";
            true
        }
        ("wallpaper_type", 6) => {
            let cur = TYPOGRAPHY_FONTS.iter().position(|&x| x == s.typography).unwrap_or(0);
            s.typography = TYPOGRAPHY_FONTS[slider_index(cur, TYPOGRAPHY_FONTS.len(), mode)];
            true
        }
        ("visual_effects", idx) => {
            let target = match idx {
                0 => Some(&mut s.dark_mode),
                1 => Some(&mut s.increase_contrast),
                2 => Some(&mut s.reduce_motion),
                _ => None,
            };
            if let Some(flag) = target {
                match mode {
                    DetailAdjust::Left => *flag = false,
                    DetailAdjust::Right => *flag = true,
                    DetailAdjust::Activate | DetailAdjust::SetSegment(_) => *flag = !*flag,
                }
            }
            true
        }
        ("system_inputs", idx) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if idx == 0 {
                s.current_group = "inputs";
                s.selected_detail_option = 0;
                s.detail_back_text = "‹ System & Inputs";
            } else if idx == 1 {
                s.all_apps_open = true;
                s.selected_all_app = 0;
                s.settings_open = false;
            } else {
                s.current_group = "samsung";
                s.selected_detail_option = 0;
                s.detail_back_text = "‹ System & Inputs";
            }
            true
        }
        ("background", opt) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if !matches!(mode, DetailAdjust::Right) && opt >= 0 && (opt as usize) < WALLPAPERS.len() {
                s.wallpaper_source = "Built-in";
                s.wallpaper_idx = opt as usize;
                s.dock_frost_cache.borrow_mut().take();
                save_art_wallpaper_for_dream(app, s.wallpaper_idx);
            }
            true
        }
        ("inputs", opt) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if !matches!(mode, DetailAdjust::Right) && opt >= 0 && (opt as usize) < HDMI_IDS.len() {
                let id = HDMI_IDS[opt as usize];
                launch_tv_input(app, id);
            }
            true
        }
        ("samsung", opt) => {
            if matches!(mode, DetailAdjust::Left) {
                return false;
            }
            if !matches!(mode, DetailAdjust::Right) {
                if opt == 0 {
                    launch_settings(app);
                } else {
                    launch_home(app);
                }
            }
            true
        }
        _ => !matches!(mode, DetailAdjust::Left),
    }
}

fn handle_detail_ok(win: &MainWindow, s: &mut AppState, app: &slint::android::AndroidApp) {
    let _ = adjust_detail_setting(win, s, app, DetailAdjust::Activate);
}

fn sync_ui(win: &MainWindow, s: &AppState) {
    win.set_active_zone(s.active_zone.into());
    win.set_selected_app(s.selected_app as i32);
    win.set_selected_input(s.selected_input as i32);
    win.set_selected_util(s.selected_util as i32);
    win.set_selected_setting(s.selected_setting as i32);
    win.set_selected_detail_option(s.selected_detail_option);
    win.set_settings_open(s.settings_open);
    win.set_settings_detail(s.settings_detail);
    win.set_wallpaper_idx(s.wallpaper_idx as i32);
    let use_live = s.wallpaper_source != "Built-in" && s.live_wallpaper_image.size().width > 0;
    let hovered_bg = s.settings_open
        && s.settings_detail
        && s.current_group == "background"
        && s.selected_detail_option >= 0
        && (s.selected_detail_option as usize) < WALLPAPERS.len();
    let hovered_fetched_item = if s.settings_open
        && s.settings_detail
        && s.current_group == "fetched_wp"
        && s.selected_detail_option >= 1
    {
        s.fetched_items.get((s.selected_detail_option - 1) as usize)
    } else {
        None
    };
    let hovered_fetched_img = hovered_fetched_item
        .and_then(|hf| get_fetched_thumb_image(s.app.as_ref(), s, &hf.id));
    let preview_idx = if hovered_bg {
        s.selected_detail_option as usize
    } else {
        s.wallpaper_idx
    };
    let preview_live = if hovered_bg {
        false
    } else if hovered_fetched_img.as_ref().map(|img| img.size().width > 0).unwrap_or(false) {
        true
    } else {
        use_live
    };
    win.set_use_live_wallpaper(use_live);
    win.set_preview_wallpaper_idx(preview_idx as i32);
    win.set_preview_use_live(preview_live);
    if use_live {
        if *s.cached_live_ts.borrow() != s.last_live_timestamp {
            win.set_live_wallpaper_image(s.live_wallpaper_image.clone());
            *s.cached_live_ts.borrow_mut() = s.last_live_timestamp.clone();
        }
    } else if *s.cached_builtin_idx.borrow() != Some(s.wallpaper_idx) {
        if s.builtin_wallpaper_image.size().width > 0 && s.cached_builtin_idx.borrow().is_none() {
            win.set_builtin_wallpaper_image(s.builtin_wallpaper_image.clone());
        } else {
            let wp_id = WALLPAPERS[s.wallpaper_idx.min(WALLPAPERS.len() - 1)].id;
            if let Some(img) = s.app.as_ref().and_then(|a| load_asset_wallpaper(a, wp_id, s.max_ui_w, s.max_ui_h)) {
                win.set_builtin_wallpaper_image(img);
            }
        }
        *s.cached_builtin_idx.borrow_mut() = Some(s.wallpaper_idx);
    }
    let desired_preview_key = if let (Some(hf), Some(_)) = (hovered_fetched_item, hovered_fetched_img.as_ref()) {
        format!("hover:{}", hf.id)
    } else {
        format!("live:{}", s.last_live_timestamp)
    };
    if *s.cached_preview_key.borrow() != desired_preview_key {
        if let Some(hover_img) = hovered_fetched_img.clone() {
            win.set_live_preview_image(hover_img);
        } else {
            win.set_live_preview_image(s.live_preview_image.clone());
        }
        *s.cached_preview_key.borrow_mut() = desired_preview_key;
    }
    win.set_current_layout(s.layout_mode.into());
    win.set_current_font(s.typography.into());
    win.set_current_material(s.material.into());
    win.set_current_focus_style(s.focus_style.into());
    win.set_current_icon_pack(s.icon_pack.clone().into());
    win.set_is_custom_icon_pack(s.icon_pack != "CleanFrame default" && s.icon_pack != "Full Color");
    win.set_now_playing_visible(s.now_playing_visible);

    // Liquid Glass Refraction & Appearance Controls
    win.set_refraction_value(s.refraction);
    win.set_refraction_display(format!("{:.2}", s.refraction).into());
    win.set_refraction_subcaption(format!("Material {{ refraction: {:.2}, depth: {:.1}pt, η: 1.50 }}", s.refraction, 12.0 + 40.0 * s.refraction).into());
    win.set_appearance_preset(s.appearance_preset.into());
    win.set_transparency_value(s.transparency);
    win.set_transparency_display(if s.appearance_preset == "Clear" {
        "Clear".into()
    } else if s.appearance_preset == "Tinted" {
        "Tinted".into()
    } else {
        format!("{:.2}", s.transparency).into()
    });
    win.set_opt_dark(s.dark_mode);
    win.set_opt_contrast(s.increase_contrast);
    win.set_opt_reduce_motion(s.reduce_motion);
    win.set_opt_reduce_transparency(s.reduce_transparency);
    win.set_opt_physics(s.physics);
    win.set_opt_liquid_merge(s.liquid_merge);
    win.set_in_appearance_panel(s.in_appearance_panel);
    win.set_appearance_focus_index(s.appearance_focus_index);

    // All Apps Studio State
    win.set_all_apps_open(s.all_apps_open);
    win.set_selected_all_app(s.selected_all_app);
    win.set_all_apps_action_open(s.all_apps_action_open);
    win.set_selected_all_app_action(s.selected_all_app_action as i32);

    // Art Mode sync
    win.set_art_mode(s.art_mode);
    if use_live && !s.live_title.is_empty() {
        win.set_art_title(s.live_title.clone().into());
        win.set_art_artist(s.live_credit.clone().into());
    } else if s.wallpaper_idx < WALLPAPERS.len() {
        let meta = &WALLPAPERS[s.wallpaper_idx];
        win.set_art_title(meta.name.into());
        win.set_art_artist(meta.credit.into());
    }
    win.set_art_saved_notice(s.art_saved_notice);

    // Caption under clock reflecting current focused item
    let app_name_holder: String;
    let caption_text = match s.active_zone {
        "apps" => {
            if let Some(item) = win.get_apps().row_data(s.selected_app) {
                app_name_holder = item.name.to_string();
                app_name_holder.as_str()
            } else if s.selected_app < APP_NAMES.len() {
                APP_NAMES[s.selected_app]
            } else {
                ""
            }
        }
        "inputs" => HDMI_LABELS[s.selected_input.min(HDMI_LABELS.len() - 1)],
        "util" => UTIL_LABELS[s.selected_util.min(UTIL_LABELS.len() - 1)],
        "media" => &s.now_playing_title,
        _ => "",
    };
    win.set_focused_caption(caption_text.into());

    let wp_name = if s.wallpaper_idx < WALLPAPERS.len() { WALLPAPERS[s.wallpaper_idx].name } else { "Photo" };
    let preview_name = if preview_idx < WALLPAPERS.len() { WALLPAPERS[preview_idx].name } else { wp_name };
    let wp_summary = if hovered_bg {
        format!("Preview: {}", preview_name)
    } else if let Some(hf) = hovered_fetched_item {
        format!("Preview: {}", hf.title)
    } else if use_live && !s.live_title.is_empty() {
        if (s.wallpaper_source == "4K Categories" || s.wallpaper_source == "Unsplash")
            && s.live_title.starts_with(s.wallpaper_category)
        {
            "4K UHD Live Photo".to_string()
        } else {
            s.live_title.clone()
        }
    } else {
        wp_name.to_string()
    };
    let interval_label = match s.auto_switch_secs {
        300 => "Every 5 min",
        900 => "Every 15 min",
        1800 => "Every 30 min",
        3600 => "Every 1 hr",
        21600 => "Every 6 hr",
        86400 => "Every 24 hr",
        _ => "Off",
    };
    let source_label = if hovered_bg || (s.wallpaper_source == "Built-in" && hovered_fetched_item.is_none()) {
        "Built-in · 4K UHD".to_string()
    } else if let Some(hf) = hovered_fetched_item {
        if hf.source == "Bing Daily" {
            "Bing Daily · 4K UHD".to_string()
        } else {
            format!("{} · {}", hf.source, hf.category)
        }
    } else if s.wallpaper_source == "Bing Daily" {
        "Bing Daily · 4K UHD".to_string()
    } else {
        format!("{} · {}", s.wallpaper_source, s.wallpaper_category)
    };
    win.set_wallpaper_summary(wp_summary.into());
    win.set_wallpaper_source_label(source_label.into());
    win.set_wallpaper_timer_label(interval_label.into());

    // Update settings overview readout values only when dirty & Settings is open
    if s.settings_open {
        let overview_sig = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            s.focus_style, s.layout_mode, s.icon_pack, s.wallpaper_source,
            s.wallpaper_category, s.wallpaper_idx, s.auto_switch_secs, s.typography,
            s.dark_mode, (s.increase_contrast as u8 * 2 + s.reduce_motion as u8)
        );
        if *s.cached_settings_sig.borrow() != overview_sig {
            *s.cached_settings_sig.borrow_mut() = overview_sig;
            let settings = win.get_settings_list();
            if let Some(mut r) = settings.row_data(0) {
                r.value = format!("{} · {} · {}", s.focus_style, s.layout_mode, s.icon_pack).into();
                settings.set_row_data(0, r);
            }
            if let Some(mut r) = settings.row_data(1) {
                let wp_label = if s.wallpaper_source == "Built-in" {
                    wp_name.to_string()
                } else if s.wallpaper_source == "Bing Daily" {
                    "Bing Daily".to_string()
                } else {
                    s.wallpaper_category.to_string()
                };
                r.value = if s.auto_switch_secs > 0 {
                    format!("{} · {} · {}", wp_label, interval_label, s.typography)
                } else {
                    format!("{} · {}", wp_label, s.typography)
                }.into();
                settings.set_row_data(1, r);
            }
            if let Some(mut r) = settings.row_data(2) {
                let mut v = Vec::new();
                if s.dark_mode { v.push("Dark Mode"); }
                if s.increase_contrast { v.push("High Contrast"); }
                if s.reduce_motion { v.push("Reduced Motion"); }
                let desc = if v.is_empty() { "Standard".to_string() } else { v.join(" · ") };
                r.value = desc.into();
                settings.set_row_data(2, r);
            }
            if let Some(mut r) = settings.row_data(3) {
                r.value = "HDMI Inputs · All Apps · TV Settings".into();
                settings.set_row_data(3, r);
            }
        }
    }

    win.set_detail_back_text(s.detail_back_text.into());
    win.set_is_fetching_wallpaper(s.is_fetching_batch || s.is_fetching_full);

    // Rebuild or update Detail Submenu Options in-place when group or values change (NOT on Up/Down highlight!)
    if s.settings_open && s.settings_detail {
        let fetched_thumb_cnt = s.fetched_thumbs.borrow().len();
        let detail_sig = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            s.current_group, s.focus_style, s.layout_mode, s.icon_pack,
            s.wallpaper_source, s.wallpaper_category, s.live_title, s.auto_switch_secs,
            s.wallpaper_idx, s.typography, s.dark_mode, s.increase_contrast,
            s.reduce_motion, s.selected_input, s.installed_icon_packs.len(),
            s.fetched_catalog_ts, s.is_fetching_batch, s.is_fetching_full,
            s.selected_fetched_id, s.fetched_items.len(), fetched_thumb_cnt
        );
        if *s.cached_detail_sig.borrow() != detail_sig {
            *s.cached_detail_sig.borrow_mut() = detail_sig;
            let mut rows: Vec<DetailOption> = Vec::new();
            match s.current_group {
                "dock_nav" => {
                    win.set_detail_title("Dock & Navigation".into());
                    win.set_detail_desc("Configure focus style, home layout, and app icon packs.".into());
                    let focus_seg = FOCUS_STYLES.iter().position(|&x| x == s.focus_style).unwrap_or(0);
                    let layout_seg = LAYOUT_MODES.iter().position(|&x| x == s.layout_mode).unwrap_or(0);
                    rows.push(detail_slider("focus_style", "Focus Style", s.focus_style, true, &FOCUS_STYLES, focus_seg));
                    rows.push(detail_slider("layout", "Home Layout", s.layout_mode, s.layout_mode == "Dock", &LAYOUT_MODES, layout_seg));
                    rows.push(detail_row("nav_icons", "nav", "Icon Pack", &format!("Current: {}", s.icon_pack), "", true));
                }
                "icons" => {
                    win.set_detail_title("Icon Pack".into());
                    win.set_detail_desc("Select app icon style or an installed theme pack.".into());
                    rows.push(detail_row("pack_default", "radio", "CleanFrame default", "Minimal white monochrome vectors on glass tiles", "", s.icon_pack == "CleanFrame default"));
                    rows.push(detail_row("pack_color", "radio", "Full Color", "Vibrant brand-colored vector icons", "", s.icon_pack == "Full Color"));
                    rows.push(detail_row("pack_system", "radio", "System Default", "Original app icons from Android TV", "", s.icon_pack == "System Default"));
                    for (pkg, name) in &s.installed_icon_packs {
                        rows.push(detail_row(
                            &format!("ext_{}", pkg),
                            "radio",
                            name,
                            &format!("Theme pack · {}", pkg),
                            "",
                            s.icon_pack == *name || s.icon_pack == *pkg,
                        ));
                    }
                    rows.push(detail_row("nav_store_icons", "nav", "Browse Icon Packs on Store", "Download new icon packs from Play / Aurora Store", "", false));
                }
                "wallpaper_type" => {
                    win.set_detail_title("Wallpaper, Icons & Typography".into());
                    win.set_detail_desc("Manage 4K feeds, categories, auto-switch timer, icons, and fonts.".into());
                    let feed_seg = WP_FEEDS.iter().position(|&x| x == s.wallpaper_source).unwrap_or(0);
                    let cat_seg = WP_CATEGORIES.iter().position(|&(full, _)| full == s.wallpaper_category).unwrap_or(0);
                    let cat_shorts: [&str; 6] = [
                        WP_CATEGORIES[0].1, WP_CATEGORIES[1].1, WP_CATEGORIES[2].1,
                        WP_CATEGORIES[3].1, WP_CATEGORIES[4].1, WP_CATEGORIES[5].1,
                    ];
                    let timer_seg = WP_TIMERS.iter().position(|&(secs, _, _)| secs == s.auto_switch_secs).unwrap_or(0);
                    let timer_shorts: [&str; 7] = [
                        WP_TIMERS[0].1, WP_TIMERS[1].1, WP_TIMERS[2].1, WP_TIMERS[3].1,
                        WP_TIMERS[4].1, WP_TIMERS[5].1, WP_TIMERS[6].1,
                    ];
                    let font_seg = TYPOGRAPHY_FONTS.iter().position(|&x| x == s.typography).unwrap_or(0);
                    let fetched_desc = if s.is_fetching_batch {
                        "Fetching curated 4K wallpapers & thumbnails...".to_string()
                    } else if !s.fetched_items.is_empty() {
                        format!(
                            "{} wallpapers fetched ({}) · Tap to browse & preview",
                            s.fetched_items.len(),
                            if s.fetched_batch_source.is_empty() { s.wallpaper_source } else { s.fetched_batch_source.as_str() }
                        )
                    } else {
                        "Browse & pick from a fetched batch of 4K wallpapers".to_string()
                    };
                    rows.push(detail_slider("wp_feed", "Wallpaper Feed", s.wallpaper_source, s.wallpaper_source != "Built-in", &WP_FEEDS, feed_seg));
                    rows.push(detail_slider(
                        "wp_cat",
                        "Wallpaper Category",
                        s.wallpaper_category,
                        s.wallpaper_source == "4K Categories",
                        &cat_shorts,
                        cat_seg,
                    ));
                    rows.push(detail_row(
                        "nav_fetched",
                        "nav",
                        "Fetched Wallpapers",
                        &fetched_desc,
                        if s.is_fetching_batch { "syncing" } else { "" },
                        s.wallpaper_source != "Built-in" && !s.fetched_items.is_empty(),
                    ));
                    rows.push(detail_slider("wp_timer", "Switch Wallpaper After", &interval_label, s.auto_switch_secs > 0, &timer_shorts, timer_seg));
                    rows.push(detail_row("nav_bg", "nav", "Built-in 4K Landscapes", &format!("Current: {} (15 4K photos)", wp_name), "", s.wallpaper_source == "Built-in"));
                    rows.push(detail_row("nav_icons", "nav", "Icon Pack", &format!("Current: {}", s.icon_pack), "", true));
                    rows.push(detail_slider("nav_font", "Typography", s.typography, false, &TYPOGRAPHY_FONTS, font_seg));
                }
                "fetched_wp" => {
                    win.set_detail_title("Fetched Wallpapers".into());
                    let active_src = if s.wallpaper_source == "Built-in" {
                        if s.fetched_batch_source.is_empty() { "4K Categories" } else { s.fetched_batch_source.as_str() }
                    } else {
                        s.wallpaper_source
                    };
                    let subtitle = if s.is_fetching_batch && s.fetched_items.is_empty() {
                        format!("Fetching catalog from {}...", active_src)
                    } else if s.is_fetching_batch {
                        format!("Loading thumbnails from {} ({})...", active_src, s.fetched_items.len())
                    } else if s.fetched_items.is_empty() {
                        "Press OK on Fetch Fresh Batch to download curated 4K photos.".to_string()
                    } else {
                        format!("{} photos ({} · {}) — Hover to preview, OK to set.", s.fetched_items.len(), s.fetched_batch_source, s.fetched_batch_category)
                    };
                    win.set_detail_desc(subtitle.into());
                    let active_scope = if active_src == "Bing Daily" {
                        "Bing Daily · 4K UHD".to_string()
                    } else if active_src == "Unsplash" {
                        "Unsplash · Curated".to_string()
                    } else {
                        format!("{} · {}", active_src, s.wallpaper_category)
                    };
                    let fetch_desc = if s.is_fetching_batch {
                        format!("Downloading previews from {}...", active_src)
                    } else {
                        format!("Load new batch from {}", active_scope)
                    };
                    let fetch_pill = if s.is_fetching_batch { "Syncing" } else { "Fetch ›" };
                    rows.push(detail_row("wp_fetch_more", "action", "Fetch Fresh Batch", &fetch_desc, fetch_pill, s.is_fetching_batch));
                    if s.fetched_items.is_empty() && s.is_fetching_batch {
                        for k in 0..6 {
                            rows.push(detail_thumb(&format!("skel_{}", k), "", None, "loading", false));
                        }
                    } else {
                        for item in &s.fetched_items {
                            let thumb_img = get_fetched_thumb_image(s.app.as_ref(), s, &item.id);
                            let active = s.wallpaper_source != "Built-in" && s.selected_fetched_id == item.id;
                            let badge_state = if active && s.is_fetching_full {
                                "4k_loading"
                            } else {
                                ""
                            };
                            rows.push(detail_thumb(&format!("fwp_{}", item.id), &item.title, thumb_img, badge_state, active));
                        }
                    }
                }
                "visual_effects" => {
                    win.set_detail_title("Accessibility & Display".into());
                    win.set_detail_desc("Adjust surface tone, focus contrast, and transition motion.".into());
                    rows.push(detail_row("dark", "toggle", "Dark Mode", "Obsidian dark panels; toggle off for frosted light sheets", "", s.dark_mode));
                    rows.push(detail_row("contrast", "toggle", "Increase Contrast", "Stronger border luminance on panels and focus rings", "", s.increase_contrast));
                    rows.push(detail_row("motion", "toggle", "Reduce Motion", "Disable focus slide transitions for instant snaps", "", s.reduce_motion));
                }
                "system_inputs" => {
                    win.set_detail_title("System & Inputs".into());
                    win.set_detail_desc("Switch HDMI sources, manage apps, or open Android TV Settings.".into());
                    rows.push(detail_row("nav_inputs", "nav", "TV Inputs & HDMI", "Switch between HDMI 1, HDMI 2, HDMI 3, and AV", "", true));
                    rows.push(detail_row("nav_apps", "nav", "Installed Applications", "Open All Applications grid & pin Dock apps", "", false));
                    rows.push(detail_row("nav_tv", "nav", "Android TV & System Settings", "Display, sound, network, and default launcher", "", false));
                }
                "background" => {
                    win.set_detail_title("Built-in 4K Landscapes".into());
                    win.set_detail_desc("15 curated native 3840×2160 photographs.".into());
                    for (idx, w) in WALLPAPERS.iter().enumerate() {
                        rows.push(detail_row(w.id, "radio", w.name, &format!("{} · {}", w.desc, w.credit), "", s.wallpaper_source == "Built-in" && s.wallpaper_idx == idx));
                    }
                }
                "inputs" => {
                    win.set_detail_title("TV Inputs".into());
                    win.set_detail_desc("Select a connected HDMI port to switch source.".into());
                    rows.push(detail_row("hdmi1", "radio", "HDMI 1 · Mac", "Connected · 4K 60Hz CEC Source", "", s.selected_input == 0));
                    rows.push(detail_row("hdmi2", "radio", "HDMI 2", "No signal · Passthrough port", "", s.selected_input == 1));
                    rows.push(detail_row("hdmi3", "radio", "HDMI 3", "Connected · Passthrough port", "", s.selected_input == 2));
                    rows.push(detail_row("av", "radio", "AV", "No signal · Composite input", "", s.selected_input == 3));
                }
                "samsung" => {
                    win.set_detail_title("System & TV Launcher".into());
                    win.set_detail_desc("Open external TV hardware preferences or system home.".into());
                    rows.push(detail_row("tv_settings", "nav", "Android TV Settings", "Picture, sound, network, and device settings", "", false));
                    rows.push(detail_row("tv_home", "nav", "Original TV Home", "Return to default system launcher", "", false));
                }
                _ => {
                    win.set_detail_title("Settings".into());
                    win.set_detail_desc("Configure launcher appearance and behavior.".into());
                }
            }

            if s.current_group == "fetched_wp" {
                let mut grid_idx: usize = 0;
                for (i, r) in rows.iter_mut().enumerate() {
                    if i == 0 {
                        r.x_pos = 0.0;
                        r.y_pos = 0.0;
                        r.row_w = 392.0;
                        r.row_h = 46.0;
                    } else {
                        let col = (grid_idx % 2) as f32;
                        let g_row = (grid_idx / 2) as f32;
                        r.x_pos = col * 200.0;
                        r.y_pos = 54.0 + g_row * 116.0;
                        r.row_w = 192.0;
                        r.row_h = 108.0;
                        grid_idx += 1;
                    }
                }
            } else {
                let mut y_acc: f32 = 0.0;
                for r in &mut rows {
                    let h = if r.kind == "slider" { 78.0 } else { 48.0 };
                    r.x_pos = 0.0;
                    r.y_pos = y_acc;
                    r.row_w = 392.0;
                    r.row_h = h;
                    y_acc += h + 6.0;
                }
            }

            let extra_cnt = if s.current_group == "fetched_wp" {
                rows.len().saturating_sub(1)
            } else {
                s.installed_icon_packs.len()
            };
            let layout_key = (s.current_group, extra_cnt);
            let same_layout = *s.cached_detail_layout.borrow() == Some(layout_key)
                && win.get_detail_options().row_count() == rows.len();
            if same_layout {
                let model = win.get_detail_options();
                for (i, row) in rows.into_iter().enumerate() {
                    model.set_row_data(i, row);
                }
            } else {
                *s.cached_detail_layout.borrow_mut() = Some(layout_key);
                s.detail_scroll_y.set(0.0);
                let list: Rc<VecModel<DetailOption>> = Rc::new(VecModel::from(rows));
                win.set_detail_options(list.into());
            }
        }

        // Keep Focus Frame & Viewport Scroll synchronized smoothly for variable-height rows & grids
        let model = win.get_detail_options();
        let count = model.row_count();
        let mut content_h: f32 = 0.0;
        for i in 0..count {
            if let Some(r) = model.row_data(i) {
                content_h = content_h.max(r.y_pos + r.row_h);
            }
        }
        win.set_detail_content_height(content_h);
        if s.selected_detail_option >= 0 && (s.selected_detail_option as usize) < count {
            if let Some(sel) = model.row_data(s.selected_detail_option as usize) {
                win.set_detail_focus_x(sel.x_pos);
                win.set_detail_focus_y(sel.y_pos);
                win.set_detail_focus_w(sel.row_w);
                win.set_detail_focus_h(sel.row_h);
                let max_scroll = (content_h - 318.0).max(0.0);
                let mut scroll = s.detail_scroll_y.get().clamp(0.0, max_scroll);
                let top = (sel.y_pos - 2.0).max(0.0);
                let bot = sel.y_pos + sel.row_h + 2.0;
                if top < scroll {
                    scroll = top;
                } else if bot > scroll + 320.0 {
                    scroll = (bot - 320.0).min(max_scroll);
                }
                let scroll = scroll.clamp(0.0, max_scroll);
                s.detail_scroll_y.set(scroll);
                win.set_detail_scroll_y(scroll);
            }
        } else {
            win.set_detail_focus_x(0.0);
            win.set_detail_focus_y(0.0);
            win.set_detail_focus_w(392.0);
            win.set_detail_focus_h(48.0);
            s.detail_scroll_y.set(0.0);
            win.set_detail_scroll_y(0.0);
        }
    }

    save_prefs_if_dirty(win, s);
}
