use serde::Deserialize;
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const MARK: &str = "GrapeIconOriginal";
const PACKAGE: &str = "app.grapegram";
const APP_NAME: &str = "grapeGram";
const ICONS: [(&str, &str); 9] = [
    ("original", "Оригинальная"),
    ("amethyst", "Аметист"),
    ("mosaic", "Мозаика"),
    ("onyx", "Оникс"),
    ("silk", "Лиловый шёлк"),
    ("neon", "Неон"),
    ("orbit", "Орбита"),
    ("graphite", "Графит"),
    ("violet", "Фиалка"),
];
const EXT_ICONS: [(&str, &str); 28] = [
    ("mole", "Mole"),
    ("echpochmak", "Echpochmak"),
    ("avatar", "Avatar"),
    ("candy", "Candy"),
    ("guitar", "Guitar"),
    ("frog", "Frog"),
    ("hamster", "Hamster"),
    ("sponge", "Sponge"),
    ("flappy", "Flappy"),
    ("nyan_cat", "Nyan Cat"),
    ("fish", "Fish"),
    ("psychosis", "Psychosis"),
    ("xp", "XP"),
    ("nasa", "NASA"),
    ("jellyfish", "Jellyfish"),
    ("human", "Human"),
    ("osu", "osu!"),
    ("cg_cherry", "Cherry"),
    ("cg_dark_cherry", "Dark Cherry"),
    ("cg_white_cherry", "White Cherry"),
    ("cg_laguna", "Laguna"),
    ("cg_aqua", "Aqua"),
    ("cg_green", "Green"),
    ("cg_lavanda", "Lavanda"),
    ("cg_violet_sunset", "Violet Sunset"),
    ("cg_sunset", "Sunset"),
    ("cg_sunrise", "Sunrise"),
    ("cg_palms", "Palms"),
];

#[derive(Deserialize)]
struct Config {
    data_base: String,
}

struct Args {
    root: PathBuf,
    config: Option<PathBuf>,
}

fn usage() -> &'static str {
    "usage: grape-materializer --root <base-checkout> [--config <client/config.json>]"
}

fn parse_args() -> Result<Args, String> {
    let mut root = None;
    let mut config = None;
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--root" => root = Some(PathBuf::from(it.next().ok_or("--root requires a path")?)),
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config requires a path")?)),
            "-h" | "--help" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument '{}'; {}", other, usage())),
        }
    }
    Ok(Args {
        root: root.ok_or_else(|| format!("--root is required; {}", usage()))?,
        config,
    })
}

fn find_repo_root(extra: Option<&Path>) -> Option<PathBuf> {
    let mut bases = Vec::new();
    if let Some(p) = extra {
        bases.push(p.to_path_buf());
    }
    if let Ok(v) = env::var("GRP_ROOT") {
        bases.push(PathBuf::from(v));
    }
    if let Ok(p) = env::current_dir() {
        bases.push(p);
    }
    if let Ok(p) = env::current_exe() {
        if let Some(parent) = p.parent() {
            bases.push(parent.to_path_buf());
        }
    }
    for base in bases {
        let mut cur = base;
        loop {
            if cur.join("client").join("overlay").join("java").is_dir()
                && cur.join("client").join("overlay").join("res").is_dir()
            {
                return Some(cur);
            }
            if !cur.pop() {
                break;
            }
        }
    }
    None
}

fn read_file(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("read {}: {}", path.display(), e))
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("write {}: {}", path.display(), e))
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("create {}: {}", dst.display(), e))?;
    let entries =
        fs::read_dir(src).map_err(|e| format!("read dir {}: {}", src.display(), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("read dir {}: {}", src.display(), e))?;
        let kind = entry
            .file_type()
            .map_err(|e| format!("stat {}: {}", entry.path().display(), e))?;
        let target = dst.join(entry.file_name());
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(&entry.path(), &target)
                .map_err(|e| format!("copy {} -> {}: {}", entry.path().display(), target.display(), e))?;
        }
    }
    Ok(())
}

fn patch_once(text: &str, anchor: &str, replacement: &str, what: &str) -> Result<String, String> {
    let n = text.matches(anchor).count();
    if n != 1 {
        return Err(format!("{}: anchor found {} times, expected 1", what, n));
    }
    Ok(text.replacen(anchor, replacement, 1))
}

fn patch_bouncycastle_dependencies(build: &str) -> Result<String, String> {
    let replacement = "configurations.configureEach {\n    resolutionStrategy.dependencySubstitution {\n        substitute(module('org.bouncycastle:bcprov-jdk15to18')).using(module('org.bouncycastle:bcprov-jdk18on:1.83'))\n    }\n}\n\ndependencies {\n    implementation 'org.bouncycastle:bcprov-jdk18on:1.83'\n";
    let patched = patch_once(build, "dependencies {\n", replacement, "Bouncy Castle dependency substitution")?;
    patch_once(
        &patched,
        "configurations.configureEach {\n    exclude group: 'androidx.recyclerview', module: 'recyclerview'\n",
        "configurations.configureEach {\n    // Keep the Android AAR implementation; remove the duplicate plain JAR from any transitive path.\n    exclude group: 'com.caverock', module: 'androidsvg'\n    exclude group: 'androidx.recyclerview', module: 'recyclerview'\n",
        "avoid duplicate AndroidSVG classes",
    )
}

/// Replaces the old app name inside `<string>` text nodes only, so resource names
/// such as `exteraless_icon_tile` and `@drawable/...` references stay intact.
fn rebrand_xml_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let idx = match [rest.find("<string "), rest.find("<string>")]
            .into_iter()
            .flatten()
            .min()
        {
            Some(v) => v,
            None => {
                out.push_str(rest);
                break;
            }
        };
        out.push_str(&rest[..idx]);
        let after = &rest[idx..];
        let gt = match after.find('>') {
            Some(g) => g,
            None => {
                out.push_str(after);
                break;
            }
        };
        let open_end = idx + gt + 1;
        out.push_str(&rest[idx..open_end]);
        let tail = &rest[open_end..];
        let close = match tail.find("</string>") {
            Some(c) => c,
            None => {
                out.push_str(tail);
                break;
            }
        };
        let content = &tail[..close];
        let tag = &rest[idx..open_end];
        let tag_lower = tag.to_ascii_lowercase();
        let preserve_credit = ["credit", "thanks", "author", "contributor", "source"]
            .iter()
            .any(|needle| tag_lower.contains(needle));
        if preserve_credit {
            out.push_str(content);
        } else {
            out.push_str(
                &content
                    .replace("exteraless", "grapeGram")
                    .replace("Exteraless", "grapeGram")
                    .replace("ExteraLess", "grapeGram")
                    .replace("exteraLess", "grapeGram")
                    .replace("ExteraGram", "grapeGram")
                    .replace("exteraGram", "grapeGram")
                    .replace("Cherrygram", "grapeGram")
                    .replace("CherryGram", "grapeGram")
                    .replace("cherrygram", "grapeGram")
                    .replace("Nagram X", "grapeGram")
                    .replace("NagramX", "grapeGram")
                    .replace("Nagramx", "grapeGram"),
            );
        }
        out.push_str("</string>");
        rest = &tail[close + "</string>".len()..];
    }
    out
}

fn expect_count(text: &str, needle: &str, expected: usize, what: &str) -> Result<(), String> {
    let n = text.matches(needle).count();
    if n != expected {
        return Err(format!("{}: '{}' found {} times, expected {}", what, needle, n, expected));
    }
    Ok(())
}

fn camel(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn disable_alias(text: &str, alias: &str) -> Result<String, String> {
    let name_anchor = format!("android:name=\"{}\"", alias);
    expect_count(text, &name_anchor, 1, "disable alias")?;
    let pos = text.find(&name_anchor).unwrap();
    let before = &text[..pos];
    let enabled_anchor = "android:enabled=\"true\"";
    let epos = before
        .rfind(enabled_anchor)
        .ok_or_else(|| format!("disable alias {}: no enabled=true before name", alias))?;
    let mut out = String::with_capacity(text.len());
    out.push_str(&before[..epos]);
    out.push_str("android:enabled=\"false\"");
    out.push_str(&before[epos + enabled_anchor.len()..]);
    out.push_str(&text[pos..]);
    Ok(out)
}

fn application_tag_text<'a>(text: &'a str, what: &str) -> Result<&'a str, String> {
    expect_count(text, "<application", 1, what)?;
    let start = text.find("<application").unwrap();
    let rel = text[start..]
        .find('>')
        .ok_or_else(|| format!("{}: <application tag not closed", what))?;
    Ok(&text[start..start + rel + 1])
}

fn patch_application_tag(
    text: &str,
    pairs: &[(&str, &str)],
    what: &str,
) -> Result<String, String> {
    let tag_span = application_tag_text(text, what)?;
    let start = text.find(tag_span).unwrap();
    let end = start + tag_span.len();
    let mut tag = tag_span.to_string();
    for (anchor, replacement) in pairs {
        tag = patch_once(&tag, anchor, replacement, what)?;
    }
    let mut out = String::with_capacity(text.len() + 64);
    out.push_str(&text[..start]);
    out.push_str(&tag);
    out.push_str(&text[end..]);
    Ok(out)
}

fn set_xml_string(text: &str, name: &str, value: &str) -> (String, usize) {
    let open = format!("<string name=\"{}\">", name);
    let close = "</string>";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut count = 0usize;
    while let Some(pos) = rest.find(&open) {
        out.push_str(&rest[..pos + open.len()]);
        rest = &rest[pos + open.len()..];
        match rest.find(close) {
            Some(end) => {
                out.push_str(value);
                out.push_str(close);
                rest = &rest[end + close.len()..];
                count += 1;
            }
            None => {
                out.push_str(rest);
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    (out, count)
}

fn set_gradle_property(text: &str, key: &str, value: &str) -> Result<String, String> {
    let prefix = format!("{}=", key);
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with(&prefix) {
            let indent_len = line.len() - line.trim_start().len();
            out.push_str(&line[..indent_len]);
            out.push_str(&prefix);
            out.push_str(value);
            if line.ends_with('\n') {
                out.push('\n');
            }
            count += 1;
        } else {
            out.push_str(line);
        }
    }
    if count != 1 {
        return Err(format!("gradle property {}: found {} times, expected 1", key, count));
    }
    Ok(out)
}

fn get_gradle_property(text: &str, key: &str) -> Result<String, String> {
    let prefix = format!("{}=", key);
    let mut found = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            found.push(rest.trim().to_string());
        }
    }
    if found.len() != 1 {
        return Err(format!("gradle property {}: found {} times, expected 1", key, found.len()));
    }
    Ok(found.remove(0))
}

fn set_nested_string(root: &mut Value, path: &[&str], value: &str) -> Result<(), String> {
    let mut cur = root;
    for key in &path[..path.len() - 1] {
        cur = cur
            .get_mut(*key)
            .ok_or_else(|| format!("json path missing object '{}'", key))?;
    }
    let obj = cur
        .as_object_mut()
        .ok_or_else(|| format!("json path '{}' is not an object", path[path.len() - 1]))?;
    obj.insert(path[path.len() - 1].to_string(), Value::String(value.to_string()));
    Ok(())
}

fn nested_string(root: &Value, path: &[&str]) -> Option<String> {
    let mut cur = root;
    for key in path {
        cur = cur.get(*key)?;
    }
    cur.as_str().map(|s| s.to_string())
}

fn alias_template(key: &str, icon_res: &str, enabled: bool) -> String {
    format!(
        r#"        <activity-alias
            android:enabled="{enabled}"
            android:name="org.telegram.messenger.GrapeIcon{camel}"
            android:targetActivity="org.telegram.ui.LaunchActivity"
            android:icon="{icon}"
            android:roundIcon="{icon}"
            android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
                <category android:name="android.intent.category.MULTIWINDOW_LAUNCHER" />
            </intent-filter>
            <meta-data android:name="android.app.shortcuts" android:resource="@xml/shortcuts" />
        </activity-alias>

"#,
        enabled = if enabled { "true" } else { "false" },
        camel = camel(key),
        icon = icon_res
    )
}

fn enum_entries() -> String {
    let mut entries = Vec::new();
    for (key, _) in ICONS.iter() {
        entries.push(format!(
            "        GRAPE_{}(\"GrapeIcon{}\", R.drawable.grape_icon_{}_selector, R.drawable.app_icon_empty_foreground, R.string.GrapeIcon{})",
            key.to_uppercase(),
            camel(key),
            key,
            camel(key)
        ));
    }
    for (id, _) in EXT_ICONS.iter() {
        entries.push(format!(
            "        EXT_{}(\"GrapeIcon{}\", R.drawable.ext_{}_background, R.drawable.ext_{}_foreground, R.string.GrapeIcon{})",
            id.to_uppercase(),
            camel(id),
            id,
            id,
            camel(id)
        ));
    }
    entries.join(",\n")
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let extra_base = args.config.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
    let repo_root = find_repo_root(extra_base.as_deref())
        .ok_or_else(|| "cannot find repo root (looked for client/overlay from --config, cwd and exe); set GRP_ROOT".to_string())?;
    let config_path = args
        .config
        .unwrap_or_else(|| repo_root.join("client").join("config.json"));
    let cfg: Config = serde_json::from_str(&read_file(&config_path)?)
        .map_err(|e| format!("parse {}: {}", config_path.display(), e))?;
    let data_base = env::var("GRP_DATA_BASE")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or(cfg.data_base);
    let client_dir = {
        let parent = config_path.parent().unwrap_or(Path::new(".")).to_path_buf();
        if parent.join("overlay").join("java").is_dir() {
            parent
        } else {
            repo_root.join("client")
        }
    };

    let proj = args.root.join("TMessagesProj");
    if !proj.is_dir() {
        return Err(format!("{} not found; pass a clean base checkout as --root", proj.display()));
    }
    let manifest_path = proj.join("src/main/AndroidManifest.xml");
    let settings_path = proj.join("src/main/java/org/telegram/ui/SettingsActivity.java");
    let launcher_path = proj.join("src/main/java/org/telegram/ui/LauncherIconController.java");
    let strings_path = proj.join("src/main/res/values/strings.xml");
    let gconf_path = proj.join("src/main/java/app/grapegram/GrapeConfig.java");
    let props_path = args.root.join("gradle.properties");
    let gs_path = proj.join("google-services.json");
    let build_path = proj.join("build.gradle");
    for p in [
        &manifest_path,
        &settings_path,
        &launcher_path,
        &strings_path,
        &gs_path,
        &build_path,
        &props_path,
    ] {
        if !p.is_file() {
            return Err(format!("missing {}", p.display()));
        }
    }

    let manifest_before = read_file(&manifest_path)?;
    if manifest_before.contains(MARK) {
        println!("already applied; nothing to do");
        return Ok(());
    }

    copy_dir(&client_dir.join("overlay/java"), &proj.join("src/main/java"))?;
    copy_dir(&client_dir.join("overlay/res"), &proj.join("src/main/res"))?;

    // The full grape artwork needs an inset when drawn as an adaptive-icon preview layer.
    for (key, _) in ICONS.iter() {
        let selector = format!(
            r#"<inset xmlns:android="http://schemas.android.com/apk/res/android"
    android:drawable="@drawable/grape_icon_{}"
    android:inset="17dp" />"#,
            key
        );
        write_file(&proj.join(format!("src/main/res/drawable/grape_icon_{}_selector.xml", key)), &selector)?;
    }

    let pem_path = client_dir
        .parent()
        .unwrap_or(Path::new("."))
        .join("data/keys/grapegram_ed25519.pub.pem");
    let pem = match env::var("GRP_PUBLIC_KEY_PEM") {
        Ok(v) => v,
        Err(_) => read_file(&pem_path)?.trim().to_string(),
    };
    let gconf = read_file(&gconf_path)?
        .replace("@DATA_BASE@", &data_base)
        .replace("@PUBLIC_KEY_PEM@", &pem.replace('\n', "\\n"));
    write_file(&gconf_path, &gconf)?;

    let row_anchor = "        items.add(UItem.asCustomShadow(topView, 200 - 12));\n";
    let row = format!(
        "{}        // grapeGram: единственный дополнительный пункт, первым в списке\n        items.add(SettingCell.Factory.of(7001, Theme.getColor(Theme.key_profile_verifiedBackground), Theme.getColor(Theme.key_profile_verifiedBackground), R.drawable.grape_icon_original, \"Настройки grapeGram\", \"настройки и возможности клиента\"));\n        items.add(UItem.asShadow(null));\n",
        row_anchor
    );
    let case_anchor = "            case -1: {\n                presentFragment(new OpenExteraSettingsActivity());\n                break;\n            }\n";
    let new_case = "            case 7001: {\n                presentFragment(new app.grapegram.GrapeSettingsActivity());\n                break;\n            }\n";
    let old_row = "        items.add(SettingCell.Factory.of(-1, 0xFF993C38, 0xFF993C38, R.drawable.exteraless_icon_tile, getString(R.string.OpenExteraPreferences), getString(R.string.OpenExteraInfo)));\n        items.add(UItem.asShadow(null));\n";
    let mut s = read_file(&settings_path)?;
    s = patch_once(&s, row_anchor, &row, "settings row")?;
    s = patch_once(&s, case_anchor, &format!("{}{}", new_case, case_anchor), "settings click")?;
    s = patch_once(&s, old_row, "        // exteraless entry moved into the grapeGram hub\n", "remove old top-level entry")?;
    s = patch_once(
        &s,
        "            case -1: {\n                presentFragment(new OpenExteraSettingsActivity());\n                break;\n            }\n",
        "            case -1: {\n                presentFragment(new app.grapegram.GrapeSettingsActivity());\n                break;\n            }\n",
        "settings legacy route",
    )?;
    write_file(&settings_path, &s)?;

    let launch_path = proj.join("src/main/java/org/telegram/ui/LaunchActivity.java");
    let mut launch = read_file(&launch_path)?;
    launch = patch_once(
        &launch,
        "                } else if (open_settings == 100) {\n                    fragment = new OpenExteraSettingsActivity();\n",
        "                } else if (open_settings == 100) {\n                    fragment = new app.grapegram.GrapeSettingsActivity();\n",
        "launch settings route",
    )?;
    write_file(&launch_path, &launch)?;

    let menu_path = proj.join("src/main/java/app/exteraless/drawer/MainMenuHelper.java");
    let mut menu = read_file(&menu_path)?;
    menu = patch_once(
        &menu,
        "                return new MenuItemInfo(R.drawable.exteraless_icon_tile, LocaleController.getString(R.string.OpenExteraPreferences),\n                        () -> fragment.presentFragment(new OpenExteraSettingsActivity()), null);\n",
        "                return new MenuItemInfo(R.drawable.grape_icon_original, LocaleController.getString(R.string.OpenExteraPreferences),\n                        () -> fragment.presentFragment(new app.grapegram.GrapeSettingsActivity()), null);\n",
        "drawer settings route",
    )?;
    write_file(&menu_path, &menu)?;

    // ExteraLess 13.3.1 already registers the app-icon selector in THEME_TYPE_BASIC.
    // Do not touch the -1 row reset above; verify the active row below instead.

    let other_path = proj.join("src/main/java/app/exteraless/settings/OpenExteraOtherActivity.java");
    let mut other = read_file(&other_path)?;
    other = patch_once(
        &other,
        "        nagramHeaderRow = addRow(\"nagramHeader\");\n        nagramSettingsRow = -1;\n        ayuMomentsRow = addRow(\"ayuMoments\");\n        nagramDividerRow = addRow();\n",
        "        nagramHeaderRow = -1;\n        nagramSettingsRow = -1;\n        ayuMomentsRow = -1;\n        nagramDividerRow = -1;\n",
        "remove duplicate ayumoments entry",
    )?;
    write_file(&other_path, &other)?;

    let location_path = proj.join("src/main/java/org/telegram/ui/LocationActivity.java");
    let mut location = read_file(&location_path)?;
    location = patch_once(
        &location,
        r#"    private final static int get_directions = 6;"#,
        r#"    private final static int get_directions = 6;
    private final static int choose_offline_map = 7;
    private final static int REQUEST_OFFLINE_MAP = 7137;"#,
        "offline map picker ids",
    )?;
    location = patch_once(
        &location,
        r#"                } else if (id == share_live_location) {"#,
        r#"                } else if (id == choose_offline_map) {
                    Intent picker = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    picker.addCategory(Intent.CATEGORY_OPENABLE);
                    picker.setType("*/*");
                    getParentActivity().startActivityForResult(picker, REQUEST_OFFLINE_MAP);
                } else if (id == share_live_location) {"#,
        "offline map picker menu action",
    )?;
    location = patch_once(
        &location,
        r#"            mapTypeButton.addSubItem(map_list_menu_map, R.drawable.msg_map, "Standard OSM");
            mapTypeButton.addSubItem(map_list_menu_satellite, R.drawable.msg_map, "Wikimedia");
            mapTypeButton.addSubItem(map_list_menu_hybrid, R.drawable.msg_map, "Carto Dark");"#,
        r#"            mapTypeButton.addSubItem(map_list_menu_map, R.drawable.msg_map, "Mapsforge / OSM");
            mapTypeButton.addSubItem(choose_offline_map, R.drawable.msg_download, "Импорт офлайн-карты (.map)");"#,
        "Mapsforge map menu and offline import",
    )?;
    if !location.contains("public void onActivityResultFragment(int requestCode, int resultCode, Intent data)") {
        let end = location.rfind('}').ok_or("LocationActivity final brace")?;
        location.insert_str(end, r#"
    @Override
    public void onActivityResultFragment(int requestCode, int resultCode, Intent data) {
        super.onActivityResultFragment(requestCode, resultCode, data);
        if (requestCode != REQUEST_OFFLINE_MAP || resultCode != Activity.RESULT_OK
                || data == null || data.getData() == null || getParentActivity() == null) {
            return;
        }
        try {
            java.io.File mapsDir = new java.io.File(ApplicationLoader.applicationContext.getFilesDir(), "maps");
            if (!mapsDir.exists() && !mapsDir.mkdirs()) {
                throw new java.io.IOException("Не удалось создать папку карт");
            }
            java.io.File target = new java.io.File(mapsDir, "selected.map");
            try (java.io.InputStream input = getParentActivity().getContentResolver().openInputStream(data.getData());
                 java.io.OutputStream output = new java.io.FileOutputStream(target)) {
                if (input == null) {
                    throw new java.io.IOException("Не удалось открыть файл карты");
                }
                byte[] buffer = new byte[64 * 1024];
                int count;
                while ((count = input.read(buffer)) != -1) {
                    output.write(buffer, 0, count);
                }
                output.flush();
            }
            if (mapView instanceof OSMDroidMapsProvider.OSMDroidMapView) {
                ((OSMDroidMapsProvider.OSMDroidMapView) mapView).reloadMaps();
            }
            android.widget.Toast.makeText(getParentActivity(), "Офлайн-карта Mapsforge подключена", android.widget.Toast.LENGTH_LONG).show();
        } catch (Exception e) {
            FileLog.e(e);
            android.widget.Toast.makeText(getParentActivity(), "Не удалось загрузить карту: " + e.getMessage(), android.widget.Toast.LENGTH_LONG).show();
        }
    }
"#);
    }
    write_file(&location_path, &location)?;

    let chats_path = proj.join("src/main/java/app/exteraless/settings/OpenExteraChatsActivity.java");
    let mut chats = read_file(&chats_path)?;
    chats = patch_once(
        &chats,
        "        aiChatRow = addRow(\"aiChat\");\n",
        "        aiChatRow = -1;\n",
        "remove duplicate ai entry",
    )?;
    write_file(&chats_path, &chats)?;

    let profile_path = proj.join("src/main/java/org/telegram/ui/ProfileActivity.java");
    let mut profile = read_file(&profile_path)?;
    profile = patch_once(
        &profile,
        "        badgeDrawable.setParticles(false, animated);\n",
        "        badgeDrawable.setParticles(true, animated);\n",
        "badge particles",
    )?;
    write_file(&profile_path, &profile)?;

    profile = patch_once(
        &profile,
        "    private AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable badgeDrawable;",
        "    private android.graphics.drawable.Drawable badgeDrawable;",
        "use local grape icon in profile instead of чужой custom emoji",
    )?;
    profile = patch_once(
        &profile,
        "        badgeDrawable = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(nameTextView, AndroidUtilities.dp(24), AnimatedEmojiDrawable.CACHE_TYPE_KEYBOARD);",
        "        badgeDrawable = nameTextView.getContext().getDrawable(R.drawable.grape_badge);\n            if (badgeDrawable != null) {\n                badgeDrawable.setBounds(0, 0, AndroidUtilities.dp(20), AndroidUtilities.dp(20));\n                badgeDrawable.setTint(getThemedColor(Theme.key_profile_verifiedBackground));\n            }",
        "profile local grape badge drawable",
    )?;
    profile = profile.replace(
        "            if (fragmentViewAttached) {\n                badgeDrawable.attach();\n            }\n",
        "",
    );
    profile = profile.replace("        badgeDrawable.set(badge.getDocumentId(), animated);\n        badgeDrawable.setParticles(true, animated);\n", "");
    profile = profile.replace("badgeDrawable.attach();", "");
    profile = profile.replace("badgeDrawable.detach();", "");
    profile = profile.replace(
        "        if (badgeDrawable != null) {\n            badgeDrawable.setColor(ColorUtils.blendARGB(ColorUtils.blendARGB(fromColor, 0x99ffffff, progress), getThemedColor(Theme.key_player_actionBarTitle), mediaHeaderAnimationProgress));\n        }\n",
        "",
    );
    profile = profile.replace(
        "                if (badgeDrawable != null) {\n                    badgeDrawable.attach();\n                }\n",
        "",
    );
    profile = profile.replace(
        "                if (badgeDrawable != null) {\n                    badgeDrawable.detach();\n                }\n",
        "",
    );
    write_file(&profile_path, &profile)?;

    // Surface verified grapeGram badges in Telegram's reusable dialog/member rows.
    let user_cell_path = proj.join("src/main/java/org/telegram/ui/Cells/UserCell.java");
    let mut user_cell = read_file(&user_cell_path)?;
    user_cell = patch_once(
        &user_cell,
        "import org.telegram.messenger.FileLog;\n",
        "import org.telegram.messenger.FileLog;\nimport com.exteragram.messenger.api.dto.BadgeDTO;\nimport com.exteragram.messenger.badges.BadgesController;\n",
        "UserCell badge imports",
    )?;
    user_cell = patch_once(
        &user_cell,
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable emojiStatus;\n",
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable emojiStatus;\n    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable grapeBadge;\n",
        "UserCell badge drawable field",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        emojiStatus = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(nameTextView, dp(20));\n",
        "        emojiStatus = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(nameTextView, dp(20));\n        grapeBadge = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(nameTextView, dp(20));\n",
        "UserCell badge drawable init",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        if (currentUser != null && MessagesController.getInstance(currentAccount).isPremiumUser(currentUser) && !MessagesController.getInstance(currentAccount).premiumFeaturesBlocked()) {\n",
        "        BadgeDTO grapeBadgeInfo = currentUser == null ? null : BadgesController.INSTANCE.getBadge(currentUser);\n        if (grapeBadgeInfo != null) {\n            grapeBadge.set(grapeBadgeInfo.getDocumentId(), false);\n            grapeBadge.setColor(Theme.getColor(Theme.key_chats_verifiedBackground, resourcesProvider));\n            grapeBadge.setParticles(true, false);\n            nameTextView.setRightDrawable(grapeBadge);\n            nameTextView.setRightDrawableTopPadding(-dp(0.5f));\n        } else if (currentUser != null && MessagesController.getInstance(currentAccount).isPremiumUser(currentUser) && !MessagesController.getInstance(currentAccount).premiumFeaturesBlocked()) {\n",
        "UserCell badge display",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        if (id == NotificationCenter.emojiLoaded) {\n            nameTextView.invalidate();\n        }\n",
        "        if (id == NotificationCenter.emojiLoaded) {\n            nameTextView.invalidate();\n        } else if (id == NotificationCenter.updateInterfaces && account == currentAccount) {\n            int mask = args != null && args.length > 0 && args[0] instanceof Integer\n                    ? (Integer) args[0] : 0;\n            if ((mask & MessagesController.UPDATE_MASK_EMOJI_STATUS) != 0) {\n                update(0);\n            }\n        }\n",
        "UserCell badge refresh notification",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        emojiStatus.attach();\n        botVerification.attach();\n",
        "        emojiStatus.attach();\n        botVerification.attach();\n        grapeBadge.attach();\n        NotificationCenter.getInstance(currentAccount).addObserver(this, NotificationCenter.updateInterfaces);\n",
        "UserCell badge attach",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        emojiStatus.detach();\n        botVerification.detach();\n",
        "        emojiStatus.detach();\n        botVerification.detach();\n        grapeBadge.detach();\n        NotificationCenter.getInstance(currentAccount).removeObserver(this, NotificationCenter.updateInterfaces);\n",
        "UserCell badge detach",
    )?;
    write_file(&user_cell_path, &user_cell)?;

    user_cell = patch_once(
        &user_cell,
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable grapeBadge;",
        "    private final android.graphics.drawable.Drawable grapeBadge;",
        "UserCell local grape badge field",
    )?;
    user_cell = patch_once(
        &user_cell,
        "        grapeBadge = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(nameTextView, dp(20));",
        "        grapeBadge = context.getDrawable(R.drawable.grape_badge);\n        if (grapeBadge != null) {\n            grapeBadge.setBounds(0, 0, dp(18), dp(18));\n            grapeBadge.setTint(Theme.getColor(Theme.key_chats_verifiedBackground, resourcesProvider));\n        }",
        "UserCell local grape badge drawable",
    )?;
    user_cell = user_cell.replace(
        "            grapeBadge.set(grapeBadgeInfo.getDocumentId(), false);\n            grapeBadge.setColor(Theme.getColor(Theme.key_chats_verifiedBackground, resourcesProvider));\n            grapeBadge.setParticles(true, false);\n",
        "",
    );
    user_cell = user_cell.replace("        grapeBadge.attach();\n", "");
    user_cell = user_cell.replace("        grapeBadge.detach();\n", "");
    write_file(&user_cell_path, &user_cell)?;

    // Surface the same signed badge in the one-to-one/group chat action-bar title.
    let chat_header_path = proj.join("src/main/java/org/telegram/ui/Components/ChatAvatarContainer.java");
    let mut chat_header = read_file(&chat_header_path)?;
    chat_header = patch_once(
        &chat_header,
        "import com.radolyn.ayugram.utils.LastSeenHelper;\n",
        "import com.radolyn.ayugram.utils.LastSeenHelper;\nimport com.exteragram.messenger.api.dto.BadgeDTO;\nimport com.exteragram.messenger.badges.BadgesController;\n",
        "chat header badge imports",
    )?;
    chat_header = patch_once(
        &chat_header,
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable botVerificationDrawable;\n",
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable botVerificationDrawable;\n    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable grapeBadgeDrawable;\n",
        "chat header badge field",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        botVerificationDrawable = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(titleTextView, dp(17));\n",
        "        botVerificationDrawable = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(titleTextView, dp(17));\n        grapeBadgeDrawable = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(titleTextView, dp(24));\n",
        "chat header badge init",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        titleTextView.setText(value);\n        titleTextView.setScrollNonFitText(scrollable || isCentered());\n",
        "        titleTextView.setText(value);\n        titleTextView.setScrollNonFitText(scrollable || isCentered());\n        TLRPC.User grapeBadgeUser = parentFragment == null ? null : parentFragment.getCurrentUser();\n        BadgeDTO grapeBadgeInfo = grapeBadgeUser == null ? null : BadgesController.INSTANCE.getBadge(grapeBadgeUser);\n",
        "chat header badge lookup",
    )?;
    chat_header = patch_once(
        &chat_header,
        "            primaryDrawable = !badges.isEmpty() ? badges.get(0) : null;\n            secondaryDrawable = badges.size() > 1 ? badges.get(1) : null;\n",
        "            if (grapeBadgeInfo != null && badges.isEmpty()) {\n                primaryDrawable = grapeBadgeDrawable;\n                rightDrawableContentDescription = \"grapeGram\";\n            } else {\n                primaryDrawable = !badges.isEmpty() ? badges.get(0) : null;\n            }\n            secondaryDrawable = badges.size() > 1 ? badges.get(1) : null;\n",
        "chat header badge display",
    )?;
    chat_header = patch_once(
        &chat_header,
        "            NotificationCenter.getGlobalInstance().addWeakObserver(this, NotificationCenter.emojiLoaded);\n",
        "            NotificationCenter.getGlobalInstance().addWeakObserver(this, NotificationCenter.emojiLoaded);\n            NotificationCenter.getInstance(currentAccount).addWeakObserver(this, NotificationCenter.updateInterfaces);\n",
        "chat header badge observer",
    )?;
    chat_header = patch_once(
        &chat_header,
        "            NotificationCenter.getGlobalInstance().removeObserver(this, NotificationCenter.emojiLoaded);\n",
        "            NotificationCenter.getGlobalInstance().removeObserver(this, NotificationCenter.emojiLoaded);\n            NotificationCenter.getInstance(currentAccount).removeObserver(this, NotificationCenter.updateInterfaces);\n",
        "chat header badge observer removal",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        if (botVerificationDrawable != null) {\n            botVerificationDrawable.attach();\n        }\n",
        "        if (botVerificationDrawable != null) {\n            botVerificationDrawable.attach();\n        }\n        grapeBadgeDrawable.attach();\n",
        "chat header badge attach",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        if (botVerificationDrawable != null) {\n            botVerificationDrawable.detach();\n        }\n",
        "        if (botVerificationDrawable != null) {\n            botVerificationDrawable.detach();\n        }\n        grapeBadgeDrawable.detach();\n",
        "chat header badge detach",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        } else if (id == NotificationCenter.savedMessagesDialogsUpdate) {\n            updateSubtitle(true);\n        }\n",
        "        } else if (id == NotificationCenter.updateInterfaces && account == currentAccount && parentFragment != null) {\n            int mask = args != null && args.length > 0 && args[0] instanceof Integer\n                    ? (Integer) args[0] : 0;\n            if ((mask & MessagesController.UPDATE_MASK_EMOJI_STATUS) != 0) {\n                TLRPC.User user = parentFragment.getCurrentUser();\n                if (user != null) {\n                    setTitle(titleTextView.getText(), user.scam, user.fake, user.verified,\n                            MessagesController.getInstance(currentAccount).isPremiumUser(user)\n                                    && !MessagesController.getInstance(currentAccount).premiumFeaturesBlocked(),\n                            user.emoji_status, false);\n                }\n            }\n        } else if (id == NotificationCenter.savedMessagesDialogsUpdate) {\n            updateSubtitle(true);\n        }\n",
        "chat header badge refresh",
    )?;
    write_file(&chat_header_path, &chat_header)?;

    chat_header = patch_once(
        &chat_header,
        "    private final AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable grapeBadgeDrawable;",
        "    private final android.graphics.drawable.Drawable grapeBadgeDrawable;",
        "chat header local grape badge field",
    )?;
    chat_header = patch_once(
        &chat_header,
        "        grapeBadgeDrawable = new AnimatedEmojiDrawable.SwapAnimatedEmojiDrawable(titleTextView, dp(24));",
        "        grapeBadgeDrawable = titleTextView.getContext().getDrawable(R.drawable.grape_badge);\n        if (grapeBadgeDrawable != null) {\n            grapeBadgeDrawable.setBounds(0, 0, dp(20), dp(20));\n            grapeBadgeDrawable.setTint(getThemedColor(Theme.key_profile_verifiedBackground));\n        }",
        "chat header local grape badge drawable",
    )?;
    chat_header = chat_header.replace(
        "            grapeBadgeDrawable.set(grapeBadgeInfo.getDocumentId(), animated);\n            grapeBadgeDrawable.setColor(getThemedColor(Theme.key_profile_verifiedBackground));\n            grapeBadgeDrawable.setParticles(true, animated);\n",
        "",
    );
    chat_header = chat_header.replace("        grapeBadgeDrawable.attach();\n", "");
    chat_header = chat_header.replace("        grapeBadgeDrawable.detach();\n", "");
    write_file(&chat_header_path, &chat_header)?;



    let nox = "NOX(\"NoxIcon\", R.mipmap.icon_2_background_sa, R.mipmap.icon_foreground_sa, R.string.AppIconNox);";
    let enum_replacement = format!(
        "{},\n{};",
        &nox[..nox.len() - 1],
        enum_entries()
    );
    let mut l = read_file(&launcher_path)?;
    l = patch_once(&l, nox, &enum_replacement, "icon enum")?;
    l = patch_once(
        &l,
        "        setIcon(LauncherIcon.EXTERALESS);",
        "        setIcon(LauncherIcon.GRAPE_ORIGINAL);",
        "default icon",
    )?;
    l = patch_once(
        &l,
        "|| i == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && icon == LauncherIcon.EXTERALESS;",
        "|| i == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && icon == LauncherIcon.GRAPE_ORIGINAL;",
        "isEnabled default",
    )?;
    write_file(&launcher_path, &l)?;

    let app_icons_path = proj.join("src/main/java/app/exteraless/appicons/AppIcons.java");
    let mut app_icons = read_file(&app_icons_path)?;
    app_icons = patch_once(
        &app_icons,
        r#"        for (LauncherIcon icon : LauncherIcon.values()) {
            if (!icon.premium || !blocked || LauncherIconController.isEnabled(icon)) {"#,
        r#"        for (LauncherIcon icon : LauncherIcon.values()) {
            if (!icon.name().startsWith("GRAPE_") && !icon.name().startsWith("EXT_")) {
                continue;
            }
            if (!icon.premium || !blocked || LauncherIconController.isEnabled(icon)) {"#,
        "show only grapeGram and selected icon packs in picker",
    )?;
    app_icons = patch_once(
        &app_icons,
        "        return LauncherIcon.EXTERALESS;",
        "        return LauncherIcon.GRAPE_ORIGINAL;",
        "grapeGram icon picker default",
    )?;
    write_file(&app_icons_path, &app_icons)?;

    let mut m = disable_alias(&manifest_before, "org.telegram.messenger.ExteralessIcon")?;
    m = m.replace(
        r#"        <package android:name="com.google.android.apps.maps"/>
"#,
        "",
    );
    m = m.replace(
        r#"        <uses-library android:name="com.google.android.maps" android:required="false"/>
"#,
        "",
    );
    m = patch_once(
        &m,
        r#"        <meta-data android:name="com.google.android.geo.API_KEY" android:value="${MAPS_API_KEY}" />"#,
        "",
        "remove Google Maps API key metadata",
    )?;

    let aliases = ICONS
        .iter()
        .map(|(key, _)| alias_template(key, &format!("@drawable/grape_icon_{}", key), *key == "original"))
        .chain(EXT_ICONS.iter().map(|(id, _)| {
            alias_template(id, &format!("@mipmap/ext_icon_{}", id), false)
        }))
        .collect::<String>();
    m = patch_once(&m, "    </application>", &format!("{}    </application>", aliases), "manifest aliases")?;
    m = patch_application_tag(
        &m,
        &[
            ("android:icon=\"@mipmap/ic_launcher_exteraless\"", "android:icon=\"@drawable/grape_icon_original\""),
            ("android:label=\"@string/NagramX\"", "android:label=\"@string/AppName\""),
            ("android:roundIcon=\"@mipmap/ic_launcher_exteraless_round\"", "android:roundIcon=\"@drawable/grape_icon_original\""),
        ],
        "manifest application tag",
    )?;
    m = patch_once(&m, "        tools:replace=\"android:supportsRtl\"\n", "", "supportsRtl warning")?;
    m = m
        .replace("@mipmap/ic_launcher_exteraless_round", "@drawable/grape_icon_original")
        .replace("@mipmap/ic_launcher_exteraless", "@drawable/grape_icon_original")
        .replace("vnd.com.exteraless.app.android", "vnd.app.grapegram.android")
        .replace("\"com.exteraless.app\"", "\"app.grapegram\"");
    write_file(&manifest_path, &m)?;

    let st = read_file(&strings_path)?;
    let add = ICONS
        .iter()
        .map(|(key, name)| format!("    <string name=\"GrapeIcon{}\">{}</string>\n", camel(key), name))
        .chain(
            EXT_ICONS
                .iter()
                .map(|(id, name)| format!("    <string name=\"GrapeIcon{}\">{}</string>\n", camel(id), name)),
        )
        .collect::<String>();
    let (st_new, n) = set_xml_string(&st, "AppName", APP_NAME);
    if n != 1 {
        return Err(format!("strings AppName: found {} times, expected 1", n));
    }
    let st_new = patch_once(&st_new, "</resources>", &format!("{}</resources>", add), "strings")?;
    write_file(&strings_path, &st_new)?;

    let res_dir = proj.join("src/main/res");
    for entry in fs::read_dir(&res_dir).map_err(|e| format!("read dir {}: {}", res_dir.display(), e))? {
        let entry = entry.map_err(|e| format!("read dir {}: {}", res_dir.display(), e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name == "values" || name.starts_with("values-")) || !entry.path().is_dir() {
            continue;
        }
        let path = entry.path().join("strings.xml");
        if !path.is_file() {
            continue;
        }
        let mut text = read_file(&path)?;
        let (updated, n) = set_xml_string(&text, "AppName", APP_NAME);
        if n > 0 {
            if n != 1 {
                return Err(format!("{}: AppName found {} times, expected at most 1", path.display(), n));
            }
            text = updated;
        }
        let (updated, n) = set_xml_string(&text, "Page1Title", APP_NAME);
        if n > 0 {
            text = updated;
        }
        let (updated, n) = set_xml_string(&text, "Page1Message",
            "The world\\'s **fastest** messaging app. It is free and secure.");
        if n > 0 {
            text = updated;
        }
        write_file(&path, &text)?;
    }

    for entry in fs::read_dir(&res_dir).map_err(|e| format!("read dir {}: {}", res_dir.display(), e))? {
        let entry = entry.map_err(|e| format!("read dir {}: {}", res_dir.display(), e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name == "values" || name.starts_with("values-")) || !entry.path().is_dir() {
            continue;
        }
        for file in fs::read_dir(entry.path())
            .map_err(|e| format!("read dir {}: {}", entry.path().display(), e))?
        {
            let file = file.map_err(|e| format!("read dir {}: {}", entry.path().display(), e))?;
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("xml") || !path.is_file() {
                continue;
            }
            let original = read_file(&path)?;
            let mut text = original.replace(">exteraless<", ">grapeGram<");
            text = rebrand_xml_strings(&text);
            if text != original {
                write_file(&path, &text)?;
            }
        }
    }

    let xml_dir = res_dir.join("xml");
    if xml_dir.is_dir() {
        for file in fs::read_dir(&xml_dir)
            .map_err(|e| format!("read dir {}: {}", xml_dir.display(), e))?
        {
            let file = file.map_err(|e| format!("read dir {}: {}", xml_dir.display(), e))?;
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("xml") || !path.is_file() {
                continue;
            }
            let original = read_file(&path)?;
            let text = original
                .replace("@mipmap/ic_launcher_exteraless_round", "@drawable/grape_icon_original")
                .replace("@mipmap/ic_launcher_exteraless", "@drawable/grape_icon_original")
                .replace("vnd.com.exteraless.app.android", "vnd.app.grapegram.android")
                .replace("\"com.exteraless.app\"", "\"app.grapegram\"");
            if text != original {
                write_file(&path, &text)?;
            }
        }
    }

    let props = set_gradle_property(&read_file(&props_path)?, "APP_PACKAGE", PACKAGE)?;
    write_file(&props_path, &props)?;

    let gs_text = read_file(&gs_path)?;
    let mut gs: Value = serde_json::from_str(&gs_text)
        .map_err(|e| format!("parse {}: {}", gs_path.display(), e))?;
    let clients = gs
        .get_mut("client")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| "google-services.json: client array missing".to_string())?;
    if clients.len() != 1 {
        return Err(format!("google-services.json: expected 1 client, found {}", clients.len()));
    }
    let mut dup = clients[0].clone();
    set_nested_string(
        &mut dup,
        &["client_info", "android_client_info", "package_name"],
        PACKAGE,
    )?;
    clients.push(dup);
    write_file(&gs_path, &format!("{}\n", serde_json::to_string_pretty(&gs).map_err(|e| e.to_string())?))?;

    let mut build = read_file(&build_path)?;
    build = patch_once(
        &build,
        "    signingConfigs {\n        release {\n",
        "    signingConfigs {\n        release {\n            storeType 'PKCS12'\n",
        "signingConfigs.release",
    )?;
    // GrapeBadges uses BC lightweight Ed25519 classes. Replace any legacy
    // transitive provider with one maintained artifact to avoid duplicate classes.
    build = patch_bouncycastle_dependencies(&build)?;
    build = patch_once(
        &build,
        "    implementation 'org.osmdroid:osmdroid-android:6.1.20'",
        "    implementation 'org.osmdroid:osmdroid-android:6.1.20'\n    implementation 'org.osmdroid:osmdroid-mapsforge:6.1.20'",
        "Mapsforge offline vector map renderer",
    )?;
    build = patch_once(&build, "            version '3.11'", "            version = '3.11'", "chaquopy version assignment")?;
    build = patch_once(
        &build,
        "        environment('CMAKE_POLICY_VERSION_MINIMUM', '3.5')",
        "        environment('CMAKE_POLICY_VERSION_MINIMUM', '3.10')",
        "Chaquopy CMake policy compatibility",
    )?;
    build = patch_once(&build, "        aidl true", "        aidl = true", "aidl assignment")?;
    build = patch_once(
        &build,
        r#"        manifestPlaceholders += [MAPS_API_KEY: mapsKey, GLYPH_API_KEY: glyphKey]"#,
        r#"        manifestPlaceholders += [GLYPH_API_KEY: glyphKey]"#,
        "remove unused Google Maps API placeholder",
    )?;
    build = build.lines()
        .filter(|line| !line.trim_start().starts_with("implementation 'com.google.android.gms:play-services-maps:"))
        .filter(|line| !line.trim_start().starts_with("def mapsKey ="))
        .filter(|line| !line.trim_start().starts_with("mapsKey = properties.getProperty"))
        .filter(|line| !line.trim_start().starts_with("mapsKey = System.getenv"))
        .collect::<Vec<_>>()
        .join("\n");
    build.push('\n');

    build = patch_once(
        &build,
        "                arguments '-DANDROID_STL=c++_static', '-DANDROID_PLATFORM=android-27', '-DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON'",
        "                arguments '-DANDROID_STL=c++_static', '-DANDROID_PLATFORM=android-27', '-DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON', '-DCMAKE_SUPPRESS_DEVELOPER_WARNINGS=ON', '-DCMAKE_WARN_DEPRECATED=OFF', '-DCMAKE_C_FLAGS=-w', '-DCMAKE_CXX_FLAGS=-w'",
        "suppress inherited CMake and native compiler warnings",
    )?;
    build = patch_once(
        &build,
        "            String gramName = 'exteraless'",
        "            String gramName = 'grapeGram'",
        "apk file name",
    )?;
    write_file(&build_path, &build)?;

    let settings_root = args.root.join("settings.gradle");
    let mut settings_root_text = read_file(&settings_root)?;
    settings_root_text = patch_once(
        &settings_root_text,
        "maven { url \"https://maven.aliucord.com/releases\" }",
        "maven { url = uri(\"https://maven.aliucord.com/releases\") }",
        "maven url assignment",
    )?;
    write_file(&settings_root, &settings_root_text)?;

    let pg_path = proj.join("proguard-rules.pro");
    let mut pg = read_file(&pg_path)?;
    if !pg.contains("grapegram: keep Ed25519 providers") {
        pg.push_str("\n# grapegram: keep Ed25519 providers (BC registers them by string name)\n");
        pg.push_str("-keep class org.bouncycastle.jcajce.provider.asymmetric.edec.** { *; }\n");
        pg.push_str("-keep class org.bouncycastle.jce.provider.BouncyCastleProvider { *; }\n");
        pg.push_str("-keepclasseswithmembers,includedescriptorclasses class app.grapegram.GrapeBadges {\n    native <methods>;\n}\n");
        pg.push_str("# grapegram: optional javax.script engine service is referenced by a dependency but not bundled\n");
        pg.push_str("-dontwarn javax.script.**\n");
        write_file(&pg_path, &pg)?;
    }

    let locale_path = proj.join("src/main/java/org/telegram/messenger/LocaleController.java");
    let mut locale = read_file(&locale_path)?;
    locale = patch_once(&locale,
        "return ApplicationLoader.applicationContext.getString(R.string.OpenExtera);",
        "return \"grapeGram\";", "app name")?;
    locale = patch_once(&locale, "return \"exteraless\";", "return \"grapeGram\";", "app name fallback")?;
    write_file(&locale_path, &locale)?;

    let intro_path = proj.join("src/main/java/org/telegram/ui/IntroActivity.java");
    let mut intro = read_file(&intro_path)?;
    intro = patch_once(&intro, "R.drawable.telegram_logo", "R.drawable.grape_icon_original", "intro wordmark")?;
    intro = patch_once(&intro,
        "for (int resId : new int[]{R.drawable.exteraless_icon_background, R.drawable.exteraless_icon_foreground}) {",
        "for (int resId : new int[]{R.drawable.grape_icon_original}) {", "intro icon")?;
    write_file(&intro_path, &intro)?;

    let google_translate_path = proj
        .join("src/main/java/tw/nekomimi/nekogram/translate/source/GoogleTranslator.kt");
    let mut google_translate = read_file(&google_translate_path)?;
    google_translate = patch_once(
        &google_translate,
        "        val urlBuilder = HttpUrl.Builder().scheme(\"https\").host(\"translate-pa.googleapis.com\")",
        "        val grapeTranslateKey = tw.nekomimi.nekogram.NekoConfig.googleCloudTranslateKey.String()\n        if (grapeTranslateKey.isEmpty()) {\n            error(\"Google Translate API key is not set\")\n        }\n        val urlBuilder = HttpUrl.Builder().scheme(\"https\").host(\"translate-pa.googleapis.com\")",
        "google translate key check",
    )?;
    let preset_google_key = concat!("AIzaSyDLEeFI5", "OtFBwYBIoK_jj5m32rZK5CkCXA");
    google_translate = patch_once(
        &google_translate,
        &format!(".addQueryParameter(\"key\", \"{}\")", preset_google_key),
        ".addQueryParameter(\"key\", grapeTranslateKey)",
        "remove preset google api key",
    )?;
    write_file(&google_translate_path, &google_translate)?;

    let translator_path = proj
        .join("src/main/java/tw/nekomimi/nekogram/translate/Translator.kt");
    let mut translator = read_file(&translator_path)?;
    translator = patch_once(
        &translator,
        "            Locale(args[0])",
        "            Locale.forLanguageTag(args[0])",
        "translator locale one",
    )?;
    translator = patch_once(
        &translator,
        "            Locale(args[0], args[1])",
        "            Locale.forLanguageTag(args[0] + \"-\" + args[1])",
        "translator locale two",
    )?;
    write_file(&translator_path, &translator)?;

    let login_path = proj.join("src/main/java/org/telegram/ui/LoginActivity.java");
    let mut login = read_file(&login_path)?;
    login = patch_once(&login,
        "    public void onResume() {\n        super.onResume();\n        if (newAccount) {",
        "    public void onResume() {\n        super.onResume();\n        app.grapegram.GrapeApiGate.maybeAsk(this);\n        if (newAccount) {",
        "mandatory api keys")?;
    write_file(&login_path, &login)?;

    let firebase_path = proj.join("src/main/java/org/telegram/messenger/FirebasePhoneNumberVerificationHelper.java");
    let mut firebase = read_file(&firebase_path)?;
    firebase = patch_once(&firebase, "req.api_id = BuildVars.APP_ID;",
        "req.api_id = tw.nekomimi.nekogram.NekoXConfig.currentAppId();", "firebase api id")?;
    firebase = patch_once(&firebase, "req.api_hash = BuildVars.APP_HASH;",
        "req.api_hash = tw.nekomimi.nekogram.NekoXConfig.currentAppHash();", "firebase api hash")?;
    write_file(&firebase_path, &firebase)?;

    // Telegram Settings > Chat Settings is ThemeActivity; do not add a duplicate row to Neko settings.

    let plugins_path = proj.join("src/main/java/app/exteraless/plugins/ui/PluginsActivity.java");
    let mut plugins = read_file(&plugins_path)?;
    plugins = patch_once(&plugins,
        "    private static final int MENU_INFO = 1;",
        "    private static final int MENU_INFO = 1;\n    private static final int MENU_LOG = 2;",
        "plugins log menu id")?;
    plugins = patch_once(&plugins,
        "                } else if (id == MENU_INFO) {\n                    presentFragment(new PluginsInfoActivity());",
        "                } else if (id == MENU_INFO) {\n                    presentFragment(new PluginsInfoActivity());\n                } else if (id == MENU_LOG) {\n                    showLogPicker();",
        "plugins log menu click")?;
    plugins = patch_once(&plugins,
        "        actionBar.createMenu().addItem(MENU_INFO, R.drawable.msg_info);",
        "        actionBar.createMenu().addItem(MENU_INFO, R.drawable.msg_info);\n        actionBar.createMenu().addItem(MENU_LOG, R.drawable.msg_log);",
        "plugins log menu button")?;
    if !plugins.contains("private void showLogPicker()") {
        let end = plugins.rfind('}').ok_or("plugins final brace")?;
        plugins.insert_str(end, r#"
    private void showLogPicker() {
        final android.content.Context context = getParentActivity();
        if (context == null) {
            return;
        }
        final java.util.List<app.exteraless.plugins.Plugin> list =
                app.exteraless.plugins.PluginsController.getInstance().getPluginsSnapshot();
        if (list == null || list.isEmpty()) {
            new org.telegram.ui.ActionBar.AlertDialog.Builder(context)
                    .setTitle("Журнал активности")
                    .setMessage("Установленных плагинов нет")
                    .setPositiveButton(org.telegram.messenger.LocaleController.getString(R.string.OK), null)
                    .show();
            return;
        }
        final CharSequence[] names = new CharSequence[list.size()];
        for (int i = 0; i < list.size(); i++) {
            names[i] = list.get(i).getDisplayName();
        }
        new org.telegram.ui.ActionBar.AlertDialog.Builder(context)
                .setTitle("Журнал активности")
                .setItems(names, (dialog, which) ->
                        presentFragment(new app.exteraless.plugins.ui.PluginActivityLogActivity(list.get(which).id)))
                .setNegativeButton(org.telegram.messenger.LocaleController.getString(R.string.Cancel), null)
                .show();
    }
"#);
    }
    write_file(&plugins_path, &plugins)?;

    let badge_controller_path = proj.join("src/main/java/com/exteragram/messenger/badges/BadgesController.java");
    let mut badge_controller = read_file(&badge_controller_path)?;
    badge_controller = patch_once(
        &badge_controller,
        "import org.telegram.messenger.UserConfig;",
        "import org.telegram.messenger.UserConfig;\nimport org.telegram.messenger.R;",
        "badge controller grape resource import",
    )?;
    badge_controller = patch_once(
        &badge_controller,
        "        factory.createEmojiBulletin(AnimatedEmojiDrawable.findDocument(account, badge.getDocumentId()), text)\n                .wrapContent()\n                .show();",
        "        android.graphics.drawable.Drawable grapeBadge = ApplicationLoader.applicationContext.getDrawable(R.drawable.grape_badge);\n        if (grapeBadge != null) {\n            grapeBadge = grapeBadge.mutate();\n            grapeBadge.setTint(Theme.getColor(Theme.key_profile_verifiedBackground, resourcesProvider));\n        }\n        factory.createSimpleBulletin(grapeBadge, text).show();",
        "use same grape badge drawable in badge bulletin",
    )?;
    write_file(&badge_controller_path, &badge_controller)?;

    let typeface_path = proj.join("src/main/java/tw/nekomimi/nekogram/helpers/TypefaceHelper.java");
    let mut typeface = read_file(&typeface_path)?;
    typeface = patch_once(
        &typeface,
        "        String title = (String) NaConfig.INSTANCE.getCustomTitle().defaultValue;",
        "        String title = com.exteragram.messenger.utils.text.LocaleUtils.getAppName();",
        "use grapeGram as default action bar title while preserving custom title mode",
    )?;
    write_file(&typeface_path, &typeface)?;

    let locale_utils_path = proj.join("src/main/java/com/exteragram/messenger/utils/text/LocaleUtils.java");
    let mut locale_utils = read_file(&locale_utils_path)?;
    locale_utils = patch_once(
        &locale_utils,
        "            return \"exteraless\";",
        "            return \"grapeGram\";",
        "LocaleUtils fallback app branding",
    )?;
    locale_utils = patch_once(
        &locale_utils,
        "            return ApplicationLoader.applicationContext.getString(R.string.OpenExtera);",
        "            return \"grapeGram\";",
        "LocaleUtils default app branding",
    )?;
    write_file(&locale_utils_path, &locale_utils)?;

    let session_cell_path = proj.join("src/main/java/org/telegram/ui/Cells/SessionCell.java");
    let mut session_cell = read_file(&session_cell_path)?;
    session_cell = patch_once(
        &session_cell,
        r#"session.app_name.contains("Nagram X") || session.app_name.contains("NagramX")
                || session.app_name.contains("exteraless")"#,
        r#"session.app_name.contains("grapeGram") || session.app_name.contains("grapegram")"#,
        "session list grapeGram identity",
    )?;
    session_cell = patch_once(
        &session_cell,
        "iconId = R.drawable.exteraless_notification;",
        "iconId = R.drawable.grape_notification;",
        "session list grape notification icon",
    )?;
    write_file(&session_cell_path, &session_cell)?;

    // Route the built-in updater to grapeGram releases rather than upstream ExteraLess.
    let updater_path = proj.join("src/main/java/app/exteraless/updater/GitHubUpdater.java");
    let mut updater = read_file(&updater_path)?;
    updater = patch_once(
        &updater,
        "private static final String REPO = \"exteraless/exteraless\";",
        "private static final String REPO = \"kesakuuta/grapeGram\";",
        "updater GitHub repository",
    )?;
    updater = patch_once(
        &updater,
        "private static final String PREFS = \"exteraless_updater\";",
        "private static final String PREFS = \"grapegram_updater\";",
        "updater preferences namespace",
    )?;
    updater = updater.replace(".header(\"User-Agent\", \"exteraless\")", ".header(\"User-Agent\", \"grapeGram\")");
    write_file(&updater_path, &updater)?;

    // Use the grapeGram monochrome mark in the actual update-install dialog.
    let update_sheet_path = proj.join("src/main/java/app/exteraless/updater/UpdateSheet.java");
    let mut update_sheet = read_file(&update_sheet_path)?;
    update_sheet = patch_once(
        &update_sheet,
        "icon.setImageResource(R.drawable.msg_download);",
        "icon.setImageResource(R.drawable.grape_notification);",
        "update dialog grapeGram icon",
    )?;
    write_file(&update_sheet_path, &update_sheet)?;

    let updater_sheet_path = proj.join("src/main/java/app/exteraless/updater/UpdaterSheet.java");
    let mut updater_sheet = read_file(&updater_sheet_path)?;
    updater_sheet = patch_once(
        &updater_sheet,
        "logo.setImageResource(R.drawable.exteraless_icon);",
        "logo.setImageResource(R.drawable.grape_icon_original);",
        "updater grapeGram logo",
    )?;
    write_file(&updater_sheet_path, &updater_sheet)?;

    let about_header_path = proj.join("src/main/java/app/exteraless/settings/AboutHeaderCell.java");
    let mut about_header = read_file(&about_header_path)?;
    about_header = patch_once(&about_header,
        "logo.setImageResource(R.drawable.exteraless_icon);",
        "logo.setImageResource(R.drawable.grape_icon_original);",
        "about header grapeGram logo")?;
    write_file(&about_header_path, &about_header)?;

    let glyph_path = proj.join("src/main/java/app/exteraless/glyph/GlyphController.java");
    let mut glyph = read_file(&glyph_path)?;
    glyph = patch_once(&glyph,
        "context.getDrawable(R.drawable.exteraless_icon_monochrome)",
        "context.getDrawable(R.drawable.grape_notification)",
        "glyph grapeGram monochrome logo")?;
    write_file(&glyph_path, &glyph)?;

    let notification_path = proj.join("src/main/java/org/telegram/messenger/NotificationsService.java");
    let mut notification = read_file(&notification_path)?;
    notification = patch_once(
        &notification,
        "setSmallIcon(R.drawable.exteraless_notification)",
        "setSmallIcon(R.drawable.grape_notification)",
        "notification service grapeGram icon",
    )?;
    write_file(&notification_path, &notification)?;

    // The actual message notification icon is selected by NotificationsController,
    // not NotificationsService. Replace both legacy ExteraLess fallbacks there.
    let notifications_controller_path = proj.join("src/main/java/org/telegram/messenger/NotificationsController.java");
    let mut notifications_controller = read_file(&notifications_controller_path)?;
    let legacy_notification_icons = notifications_controller.matches("R.drawable.exteraless_notification").count();
    if legacy_notification_icons != 2 {
        return Err(format!("notification icon: found {} legacy references, expected 2", legacy_notification_icons));
    }
    notifications_controller = notifications_controller.replace(
        "R.drawable.exteraless_notification",
        "R.drawable.grape_notification",
    );
    write_file(&notifications_controller_path, &notifications_controller)?;

    // Crash reports and exported plugin logs must identify the fork, not its upstream.
    let crash_log_path = proj.join("src/main/java/app/exteraless/crash/CrashLog.java");
    let mut crash_log = read_file(&crash_log_path)?;
    crash_log = patch_once(
        &crash_log,
        r#"report.append("exteraless ")"#,
        r#"report.append("grapeGram ")"#,
        "crash report grapeGram header",
    )?;
    write_file(&crash_log_path, &crash_log)?;

    let plugin_log_path = proj.join("src/main/java/app/exteraless/plugins/PluginLog.java");
    let mut plugin_log = read_file(&plugin_log_path)?;
    plugin_log = patch_once(
        &plugin_log,
        r#"String header = "exteraless ""#,
        r#"String header = "grapeGram ""#,
        "plugin log grapeGram header",
    )?;
    write_file(&plugin_log_path, &plugin_log)?;

    let crash_dialog_path = proj.join("src/main/java/app/exteraless/crash/CrashReportDialog.java");
    let mut crash_dialog = read_file(&crash_dialog_path)?;
    crash_dialog = patch_once(
        &crash_dialog,
        r#"ClipData.newPlainText("exteraless crash", report)"#,
        r#"ClipData.newPlainText("grapeGram crash", report)"#,
        "crash report clipboard label",
    )?;
    write_file(&crash_dialog_path, &crash_dialog)?;

    // Make Android 12+ use the system-derived Monet palette by default.
    // Explicitly selected themes in user preferences still take precedence.
    let theme_path = proj.join("src/main/java/org/telegram/ui/ActionBar/Theme.java");
    let mut theme = read_file(&theme_path)?;
    theme = patch_once(
        &theme,
        r#"themesDict.put("Monet Light", themeInfo);"#,
        r#"themesDict.put("Monet Light", currentDayTheme = defaultTheme = themeInfo);"#,
        "Material You default light theme",
    )?;
    theme = patch_once(
        &theme,
        r#"themesDict.put("Monet Dark", themeInfo);"#,
        r#"themesDict.put("Monet Dark", currentNightTheme = themeInfo);"#,
        "Material You default dark theme",
    )?;
    theme = patch_once(
        &theme,
        r#"String theme = preferences.getString("theme", null);
            if ("NekoX".equals(theme)) {
                theme = "Blue";
                preferences.edit().putString("theme", theme).apply();
            }
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Blue");
                applyingTheme.currentAccentId = DEFALT_THEME_ACCENT_ID;
            }"#,
        r#"String theme = preferences.getString("theme", null);
            if ("NekoX".equals(theme)) {
                theme = "Blue";
                preferences.edit().putString("theme", theme).apply();
            }
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Monet Light");
            }"#,
        "use Monet Light for the default day theme",
    )?;
    theme = patch_once(
        &theme,
        r#"theme = preferences.getString("nighttheme", null);
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Blue");
                applyingTheme.currentAccentId = DEFALT_THEME_ACCENT_ID;
            }"#,
        r#"theme = preferences.getString("nighttheme", null);
            if ("Default".equals(theme)) {
                currentNightTheme = themesDict.get("Monet Dark");
            }"#,
        "use Monet Dark for the default night theme",
    )?;
    write_file(&theme_path, &theme)?;

    // Enable the existing Material 3 surfaces by default. Existing explicit
    // user choices remain untouched because ConfigItem only uses these as defaults.
    let appearance_config_path = proj.join("src/main/kotlin/app/exteraless/appearance/AppearanceConfig.kt");
    let mut appearance_config = read_file(&appearance_config_path)?;
    appearance_config = patch_once(
        &appearance_config,
        r#"addConfig("OEAppearanceNewChatHeaderStyle", ConfigItem.configTypeBool, false)"#,
        r#"addConfig("OEAppearanceNewChatHeaderStyle", ConfigItem.configTypeBool, true)"#,
        "enable Material 3 chat header by default",
    )?;
    appearance_config = patch_once(
        &appearance_config,
        r#"addConfig("OEAppearanceNewNavigationBarStyle", ConfigItem.configTypeBool, false)"#,
        r#"addConfig("OEAppearanceNewNavigationBarStyle", ConfigItem.configTypeBool, true)"#,
        "enable Material 3 navigation bar by default",
    )?;
    appearance_config = patch_once(
        &appearance_config,
        r#"addConfig("OEAppearanceM3ListItems", ConfigItem.configTypeBool, false)"#,
        r#"addConfig("OEAppearanceM3ListItems", ConfigItem.configTypeBool, true)"#,
        "enable Material 3 list items by default",
    )?;
    appearance_config = patch_once(
        &appearance_config,
        r#"addConfig("OEAppearanceMd3QrScanner", ConfigItem.configTypeBool, false)"#,
        r#"addConfig("OEAppearanceMd3QrScanner", ConfigItem.configTypeBool, true)"#,
        "enable Material 3 QR scanner by default",
    )?;
    appearance_config = patch_once(
        &appearance_config,
        "/** M3-шапка чата. Дефолт false, как в exteraGram. */",
        "/** M3-шапка чата. По умолчанию включена в grapeGram. */",
        "update Material 3 chat header default documentation",
    )?;
    appearance_config = patch_once(
        &appearance_config,
        "/** M3-нижняя панель вкладок. Дефолт false, как в exteraGram. */",
        "/** M3-нижняя панель вкладок. По умолчанию включена в grapeGram. */",
        "update Material 3 navigation default documentation",
    )?;
    write_file(&appearance_config_path, &appearance_config)?;

    let appearance_activity_path = proj.join("src/main/java/app/exteraless/settings/OpenExteraAppearanceActivity.java");
    let mut appearance_activity = read_file(&appearance_activity_path)?;
    appearance_activity = patch_once(
        &appearance_activity,
        "private boolean md3Expanded;",
        "private boolean md3Expanded = true;",
        "expand Material 3 settings group by default",
    )?;
    write_file(&appearance_activity_path, &appearance_activity)?;

    let google_maps_path = proj.join("src/main/java/org/telegram/messenger/GoogleMapsProvider.java");
    write_file(&google_maps_path, r#"package org.telegram.messenger;

public final class GoogleMapsProvider extends OSMDroidMapsProvider {
}
"#)?;

    let neko_location_path = proj.join("src/main/java/tw/nekomimi/nekogram/location/NekoLocationSource.java");
    write_file(&neko_location_path, r#"package tw.nekomimi.nekogram.location;

/** Legacy Google Maps location adapter; Mapsforge uses the OSM location overlay. */
public final class NekoLocationSource {
}
"#)?;

    let maps_provider_path = proj.join("src/main/java/org/telegram/messenger/OSMDroidMapsProvider.java");
    let mut maps_provider = read_file(&maps_provider_path)?;
    maps_provider = patch_once(&maps_provider, "import android.content.Context;",
        "import android.app.Application;\nimport android.content.Context;", "Mapsforge Application import")?;
    maps_provider = patch_once(&maps_provider,
        "import org.osmdroid.tileprovider.tilesource.XYTileSource;",
        "import org.osmdroid.tileprovider.tilesource.XYTileSource;\nimport org.osmdroid.mapsforge.MapsForgeTileProvider;\nimport org.osmdroid.mapsforge.MapsForgeTileSource;\nimport org.osmdroid.tileprovider.util.SimpleRegisterReceiver;",
        "Mapsforge provider imports")?;
    maps_provider = patch_once(&maps_provider, "import java.util.List;",
        "import java.util.List;\nimport java.util.Locale;\nimport java.io.File;", "Mapsforge file and locale imports")?;
    maps_provider = patch_once(&maps_provider,
        "public class OSMDroidMapsProvider implements IMapsProvider {",
        "public class OSMDroidMapsProvider implements IMapsProvider {\n    private static boolean mapsforgeInitialized;",
        "Mapsforge initialization state")?;
    maps_provider = patch_once(&maps_provider,
        "    public void initializeMaps(Context context) {\n\n    }",
        "    public void initializeMaps(Context context) {\n        synchronized (OSMDroidMapsProvider.class) {\n            if (!mapsforgeInitialized) {\n                MapsForgeTileSource.createInstance((Application) context.getApplicationContext());\n                mapsforgeInitialized = true;\n            }\n        }\n    }",
        "initialize Mapsforge graphics factory")?;
    maps_provider = patch_once(&maps_provider,
        "        private final MapView mapView;\n\n        private ITouchInterceptor dispatchInterceptor;",
        "        private final MapView mapView;\n        private MapsForgeTileSource mapsForgeSource;\n        private OSMDroidMapImpl mapImpl;\n\n        private ITouchInterceptor dispatchInterceptor;",
        "Mapsforge map view state")?;
    maps_provider = patch_once(&maps_provider,
        "        public void getMapAsync(Consumer<IMap> callback) {\n            callback.accept(new OSMDroidMapImpl(this.mapView));\n        }",
        "        public void getMapAsync(Consumer<IMap> callback) {\n            reloadMaps();\n            mapImpl = new OSMDroidMapImpl(this.mapView);\n            mapImpl.setMapsForgeSource(mapsForgeSource);\n            callback.accept(mapImpl);\n        }\n\n        public void reloadMaps() {\n            File mapsDir = new File(mapView.getContext().getFilesDir(), \"maps\");\n            File[] files = mapsDir.listFiles((dir, name) -> name.toLowerCase(Locale.US).endsWith(\".map\"));\n            if (files == null || files.length == 0) {\n                mapsForgeSource = null;\n                mapView.setTileSource(TileSourceFactory.MAPNIK);\n            } else {\n                mapsForgeSource = MapsForgeTileSource.createFromFiles(files);\n                MapsForgeTileProvider provider = new MapsForgeTileProvider(\n                        new SimpleRegisterReceiver(mapView.getContext()), mapsForgeSource, null);\n                mapView.setTileProvider(provider);\n                mapView.setTileSource(mapsForgeSource);\n            }\n            if (mapImpl != null) {\n                mapImpl.setMapsForgeSource(mapsForgeSource);\n            }\n            mapView.invalidate();\n        }",
        "load offline Mapsforge map files")?;
    maps_provider = patch_once(&maps_provider,
        "        private boolean cameraIdleListenerAdded;\n        private OSMDroidMapImpl(MapView mapView) {",
        "        private boolean cameraIdleListenerAdded;\n        private MapsForgeTileSource mapsForgeSource;\n        private void setMapsForgeSource(MapsForgeTileSource source) { mapsForgeSource = source; }\n        private OSMDroidMapImpl(MapView mapView) {",
        "Mapsforge map type state")?;
    maps_provider = patch_once(&maps_provider,
        "        public void setMapType(int mapType) {\n            switch (mapType) {",
        "        public void setMapType(int mapType) {\n            if (mapsForgeSource != null) {\n                mapView.setTileSource(mapsForgeSource);\n                mapView.invalidate();\n                return;\n            }\n            switch (mapType) {",
        "keep Mapsforge vector source selected")?;
    write_file(&maps_provider_path, &maps_provider)?;

    let neko_config_path = proj.join("src/main/java/tw/nekomimi/nekogram/NekoConfig.java");
    let mut neko_config = read_file(&neko_config_path)?;
    neko_config = patch_once(
        &neko_config,
        r#"customSavePath = addConfig("customSavePath", configTypeString, "exteraless")"#,
        r#"customSavePath = addConfig("customSavePath", configTypeString, "grapeGram")"#,
        "default storage folder grapeGram",
    )?;
    write_file(&neko_config_path, &neko_config)?;

    let app_path = proj.join("src/main/java/org/telegram/messenger/ApplicationLoader.java");
    let mut app = read_file(&app_path)?;
    app = patch_once(
        &app,
        "            if (NekoConfig.useOSMDroidMap.Bool())\n                mapsProvider = new OSMDroidMapsProvider();\n            else {\n                mapsProvider = new GoogleMapsProvider();\n            }",
        "            mapsProvider = new OSMDroidMapsProvider();",
        "use Mapsforge-backed OSM provider instead of Google Maps",
    )?;
    app = patch_once(
        &app,
        "        NekoConfig.init();",
        r#"        NekoConfig.init();
        if ("exteraless".equals(NekoConfig.customSavePath.String()) || NekoConfig.customSavePath.String().isEmpty()) {
            NekoConfig.customSavePath.setConfigString("grapeGram");
        }"#,
        "migrate default saved files folder to grapeGram",
    )?;
    app = patch_once(&app,
        "        super.onCreate();\n\n        // The widget engine's isolated process",
        "        super.onCreate();\n        app.grapegram.GrapeBadgeBridge.syncAsync(getApplicationContext());\n\n        // The widget engine's isolated process",
        "badge bridge")?;
    write_file(&app_path, &app)?;

    // QR codes generated by the client must use the grapeGram mark, not ExteraLess.
    let qr_writer_path = proj.join("src/main/java/org/telegram/messenger/TelegramQRCodeWriter.java");
    let mut qr_writer = read_file(&qr_writer_path)?;
    qr_writer = patch_once(
        &qr_writer,
        "getResources().getDrawable(R.drawable.exteraless_icon)",
        "getResources().getDrawable(R.drawable.grape_icon_original)",
        "QR center logo grapeGram",
    )?;
    write_file(&qr_writer_path, &qr_writer)?;

    let manifest = read_file(&manifest_path)?;
    expect_count(&manifest, MARK, 1, "verify alias original")?;
    for (key, _) in ICONS.iter() {
        expect_count(
            &manifest,
            &format!("android:name=\"org.telegram.messenger.GrapeIcon{}\"", camel(key)),
            1,
            "verify aliases",
        )?;
    }
    expect_count(&manifest, "android:enabled=\"true\"\n            android:name=\"org.telegram.messenger.ExteralessIcon\"", 0, "verify old alias disabled")?;
    let app_tag = application_tag_text(&manifest, "verify application tag")?;
    expect_count(app_tag, "android:label=\"@string/AppName\"", 1, "verify label")?;
    expect_count(app_tag, "android:icon=\"@drawable/grape_icon_original\"", 1, "verify icon")?;
    expect_count(app_tag, "android:roundIcon=\"@drawable/grape_icon_original\"", 1, "verify roundIcon")?;
    let settings = read_file(&settings_path)?;
    expect_count(&settings, "case 7001:", 1, "verify settings case")?;
    expect_count(&settings, "Theme.getColor(Theme.key_profile_verifiedBackground)", 2, "verify dynamic Material You settings accent")?;
    expect_count(&settings, "0xFF7C4DFF", 0, "verify no hard-coded purple settings accent")?;
    let theme_activity = read_file(&proj.join("src/main/java/org/telegram/ui/ThemeActivity.java"))?;
    expect_count(&theme_activity, "appIconSelectorRow = rowCount++", 1, "verify Telegram Chat Settings app icon row is enabled")?;
    expect_count(&theme_activity, "new AppIconEntryCell(mContext, ThemeActivity.this)", 1, "verify native app icon selector cell")?;
    let neko_chats = read_file(&proj.join("src/main/java/tw/nekomimi/nekogram/settings/NekoChatSettingsActivity.java"))?;
    expect_count(&neko_chats, "appIconRow", 0, "verify no duplicate icon picker in Neko settings")?;
    let extera_appearance = read_file(&proj.join("src/main/java/app/exteraless/settings/OpenExteraAppearanceActivity.java"))?;
    expect_count(&extera_appearance, "AppIconsActivity", 0, "verify no app icon picker in grapeGram appearance page")?;
    let grape_settings = read_file(&client_dir.join("overlay/java/app/grapegram/GrapeSettingsActivity.java"))?;
    expect_count(&grape_settings, "UItem.asHeader(\"Внешний вид\")", 1, "verify grapeGram appearance category remains visible")?;
    let qr_writer = read_file(&qr_writer_path)?;
    expect_count(&qr_writer, "R.drawable.grape_icon_original", 1, "verify QR center grapeGram logo")?;
    expect_count(&qr_writer, "R.drawable.exteraless_icon", 0, "verify no ExteraLess QR logo remains")?;
    let profile = read_file(&proj.join("src/main/java/org/telegram/ui/ProfileActivity.java"))?;
    expect_count(&profile, "R.drawable.grape_badge", 1, "verify profile grape badge drawable")?;
    let user_cell = read_file(&proj.join("src/main/java/org/telegram/ui/Cells/UserCell.java"))?;
    expect_count(&user_cell, "R.drawable.grape_badge", 1, "verify list grape badge drawable")?;
    let chat_header = read_file(&proj.join("src/main/java/org/telegram/ui/Components/ChatAvatarContainer.java"))?;
    expect_count(&chat_header, "R.drawable.grape_badge", 1, "verify chat header grape badge drawable")?;
    let updater = read_file(&updater_path)?;
    expect_count(&updater, "kesakuuta/grapeGram", 1, "verify updater targets grapeGram releases")?;
    expect_count(&updater, "exteraless/exteraless", 0, "verify updater does not target ExteraLess releases")?;
    let updater_sheet = read_file(&updater_sheet_path)?;
    expect_count(&updater_sheet, "R.drawable.grape_icon_original", 1, "verify updater grapeGram logo")?;
    let update_sheet = read_file(&update_sheet_path)?;
    expect_count(&update_sheet, "R.drawable.grape_notification", 1, "verify update dialog grapeGram icon")?;
    expect_count(&update_sheet, "R.drawable.msg_download", 0, "verify update dialog no generic download icon")?;
    let about_header = read_file(&about_header_path)?;
    expect_count(&about_header, "R.drawable.grape_icon_original", 1, "verify About grapeGram logo")?;
    let intro = read_file(&intro_path)?;
    expect_count(&intro, "R.drawable.exteraless_icon", 0, "verify no ExteraLess intro logo")?;
    let glyph = read_file(&glyph_path)?;
    expect_count(&glyph, "R.drawable.grape_notification", 1, "verify grapeGram glyph logo")?;
    let notifications = read_file(&proj.join("src/main/java/org/telegram/messenger/NotificationsService.java"))?;
    expect_count(&notifications, "setSmallIcon(R.drawable.grape_notification)", 1, "verify grape notification icon")?;
    expect_count(&notifications, "R.drawable.exteraless_notification", 0, "verify no exteraless notification icon remains in service")?;
    let notifications_controller = read_file(&proj.join("src/main/java/org/telegram/messenger/NotificationsController.java"))?;
    expect_count(&notifications_controller, "R.drawable.grape_notification", 2, "verify grape icon for message notifications")?;
    expect_count(&notifications_controller, "R.drawable.exteraless_notification", 0, "verify no upstream icon in message notifications")?;
    let crash_log = read_file(&proj.join("src/main/java/app/exteraless/crash/CrashLog.java"))?;
    expect_count(&crash_log, r#"report.append("grapeGram ")"#, 1, "verify crash report identity")?;
    expect_count(&crash_log, r#"report.append("exteraless ")"#, 0, "verify no upstream crash report identity")?;
    let plugin_log = read_file(&proj.join("src/main/java/app/exteraless/plugins/PluginLog.java"))?;
    expect_count(&plugin_log, r#"String header = "grapeGram ""#, 1, "verify plugin log identity")?;
    expect_count(&plugin_log, r#"String header = "exteraless ""#, 0, "verify no upstream plugin log identity")?;
    let theme = read_file(&proj.join("src/main/java/org/telegram/ui/ActionBar/Theme.java"))?;
    expect_count(&theme, r#"themesDict.put("Monet Light", currentDayTheme = defaultTheme = themeInfo);"#, 1, "verify Material You default light theme")?;
    expect_count(&theme, r#"themesDict.put("Monet Dark", currentNightTheme = themeInfo);"#, 1, "verify Material You default dark theme")?;
    expect_count(&theme, r#"applyingTheme = themesDict.get("Monet Light");"#, 1, "verify default day theme selects Monet Light")?;
    expect_count(&theme, r#"currentNightTheme = themesDict.get("Monet Dark");"#, 1, "verify default night theme selects Monet Dark")?;
    let appearance_config = read_file(&proj.join("src/main/kotlin/app/exteraless/appearance/AppearanceConfig.kt"))?;
    expect_count(&appearance_config, r#"addConfig("OEAppearanceNewChatHeaderStyle", ConfigItem.configTypeBool, true)"#, 1, "verify M3 chat header default")?;
    expect_count(&appearance_config, r#"addConfig("OEAppearanceNewNavigationBarStyle", ConfigItem.configTypeBool, true)"#, 1, "verify M3 navigation default")?;
    expect_count(&appearance_config, r#"addConfig("OEAppearanceM3ListItems", ConfigItem.configTypeBool, true)"#, 1, "verify M3 list default")?;
    expect_count(&appearance_config, r#"addConfig("OEAppearanceMd3QrScanner", ConfigItem.configTypeBool, true)"#, 1, "verify M3 QR scanner default")?;
    let appearance_activity = read_file(&proj.join("src/main/java/app/exteraless/settings/OpenExteraAppearanceActivity.java"))?;
    expect_count(&appearance_activity, "private boolean md3Expanded = true;", 1, "verify expanded M3 settings group")?;
    let session_cell = read_file(&proj.join("src/main/java/org/telegram/ui/Cells/SessionCell.java"))?;
    expect_count(&session_cell, "iconId = R.drawable.grape_notification;", 1, "verify grape icon for this client session")?;
    expect_count(&session_cell, "iconId = R.drawable.exteraless_notification;", 0, "verify no exteraless session icon remains")?;
    let launcher = read_file(&launcher_path)?;
    expect_count(&launcher, "GRAPE_ORIGINAL", 3, "verify launcher enum")?;
    let props = read_file(&props_path)?;
    if get_gradle_property(&props, "APP_PACKAGE")? != PACKAGE {
        return Err("verify: APP_PACKAGE is not app.grapegram".to_string());
    }
    let build = read_file(&build_path)?;
    expect_count(&build, "defaultConfig.applicationId = APP_PACKAGE", 1, "verify applicationId")?;
    expect_count(&build, "storeType 'PKCS12'", 1, "verify signing storeType")?;
    expect_count(&build, "implementation 'org.bouncycastle:bcprov-jdk18on:1.83'", 1, "verify Ed25519 provider dependency")?;
    expect_count(&build, "substitute(module('org.bouncycastle:bcprov-jdk15to18')).using(module('org.bouncycastle:bcprov-jdk18on:1.83'))", 1, "verify legacy provider substitution")?;
    let gs: Value = serde_json::from_str(&read_file(&gs_path)?)
        .map_err(|e| format!("verify google-services.json: {}", e))?;
    let clients = gs.get("client").and_then(Value::as_array).ok_or("verify: client array missing")?;
    if clients.len() != 2 {
        return Err(format!("verify: expected 2 google-services clients, found {}", clients.len()));
    }
    let hits = clients
        .iter()
        .filter(|c| {
            nested_string(c, &["client_info", "android_client_info", "package_name"]).as_deref()
                == Some(PACKAGE)
        })
        .count();
    if hits != 1 {
        return Err(format!("verify: expected 1 client with package {}, found {}", PACKAGE, hits));
    }

    println!(
        "applied: {} icon aliases, settings entry, enum, strings, package {}, data_base {}",
        ICONS.len() + EXT_ICONS.len(),
        PACKAGE, data_base
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("grape-materializer: {}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_once_counts_anchors() {
        assert_eq!(patch_once("a X b", "X", "Y", "t").unwrap(), "a Y b");
        assert!(patch_once("a X X b", "X", "Y", "t").is_err());
        assert!(patch_once("a b", "X", "Y", "t").is_err());
    }

    #[test]
    fn monet_defaults_patch_distinct_day_and_night_blocks() {
        let day = r#"String theme = preferences.getString("theme", null);
            if ("NekoX".equals(theme)) {
                theme = "Blue";
                preferences.edit().putString("theme", theme).apply();
            }
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Blue");
                applyingTheme.currentAccentId = DEFALT_THEME_ACCENT_ID;
            }"#;
        let day_replacement = r#"String theme = preferences.getString("theme", null);
            if ("NekoX".equals(theme)) {
                theme = "Blue";
                preferences.edit().putString("theme", theme).apply();
            }
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Monet Light");
            }"#;
        let night = r#"theme = preferences.getString("nighttheme", null);
            if ("Default".equals(theme)) {
                applyingTheme = themesDict.get("Blue");
                applyingTheme.currentAccentId = DEFALT_THEME_ACCENT_ID;
            }"#;
        let night_replacement = r#"theme = preferences.getString("nighttheme", null);
            if ("Default".equals(theme)) {
                currentNightTheme = themesDict.get("Monet Dark");
            }"#;

        let mut source = format!("{day}\n{night}");
        source = patch_once(&source, day, day_replacement, "day theme").unwrap();
        source = patch_once(&source, night, night_replacement, "night theme").unwrap();
        assert!(source.contains(r#"String theme = preferences.getString("theme", null);"#));
        assert!(source.contains(r#"theme = preferences.getString("nighttheme", null);"#));
        assert!(source.contains(r#"applyingTheme = themesDict.get("Monet Light");"#));
        assert!(source.contains(r#"currentNightTheme = themesDict.get("Monet Dark");"#));
        assert!(!source.contains(r#"applyingTheme = themesDict.get("Blue");"#));
    }

    #[test]
    fn bouncycastle_dependency_is_substituted_and_added_once() {
        let input = "plugins {}\nconfigurations.configureEach {\n    exclude group: 'androidx.recyclerview', module: 'recyclerview'\n}\ndependencies {\n}\n";
        let output = patch_bouncycastle_dependencies(input).unwrap();
        assert_eq!(output.matches("implementation 'org.bouncycastle:bcprov-jdk18on:1.83'").count(), 1);
        assert_eq!(output.matches("substitute(module('org.bouncycastle:bcprov-jdk15to18'))").count(), 1);
        assert!(output.contains("using(module('org.bouncycastle:bcprov-jdk18on:1.83'))"));
        assert!(output.contains("exclude group: 'com.caverock', module: 'androidsvg'"));
    }

    #[test]
    fn set_xml_string_replaces_value_only() {
        let src = "<resources>\n    <string name=\"AppName\">old</string>\n    <string name=\"Other\">keep</string>\n</resources>";
        let (out, n) = set_xml_string(src, "AppName", "grapeGram");
        assert_eq!(n, 1);
        assert!(out.contains("<string name=\"AppName\">grapeGram</string>"));
        assert!(out.contains("<string name=\"Other\">keep</string>"));
    }

    #[test]
    fn gradle_property_roundtrip() {
        let src = "APP_VERSION_CODE=7303\nAPP_PACKAGE=com.exteraless.app\nGLYPH_API_KEY=test\n";
        let out = set_gradle_property(src, "APP_PACKAGE", "app.grapegram").unwrap();
        assert_eq!(get_gradle_property(&out, "APP_PACKAGE").unwrap(), "app.grapegram");
        assert!(out.contains("APP_VERSION_CODE=7303\n"));
        assert!(set_gradle_property("A=1\nA=2\n", "A", "x").is_err());
    }

    #[test]
    fn alias_patch_targets_named_block() {
        let src = "<activity-alias\n            android:enabled=\"true\"\n            android:name=\"org.telegram.messenger.ExteralessIcon\">";
        let out = disable_alias(src, "org.telegram.messenger.ExteralessIcon").unwrap();
        assert!(out.contains("android:enabled=\"false\"\n            android:name=\"org.telegram.messenger.ExteralessIcon\""));
        assert!(disable_alias("nothing", "org.telegram.messenger.ExteralessIcon").is_err());
    }

    #[test]
    fn application_tag_patch_is_scoped() {
        let src = "<manifest>\n    <application\n        android:icon=\"@mipmap/ic_launcher_exteraless\"\n        android:label=\"@string/NagramX\"\n        android:roundIcon=\"@mipmap/ic_launcher_exteraless_round\"\n    >\n        <intent-filter android:icon=\"@mipmap/ic_launcher_exteraless\" />\n    </application>\n</manifest>";
        let out = patch_application_tag(
            src,
            &[
                ("android:icon=\"@mipmap/ic_launcher_exteraless\"", "android:icon=\"@drawable/grape_icon_original\""),
                ("android:label=\"@string/NagramX\"", "android:label=\"@string/AppName\""),
                ("android:roundIcon=\"@mipmap/ic_launcher_exteraless_round\"", "android:roundIcon=\"@drawable/grape_icon_original\""),
            ],
            "t",
        ).unwrap();
        assert!(out.contains("android:label=\"@string/AppName\""));
        assert!(out.contains("<intent-filter android:icon=\"@mipmap/ic_launcher_exteraless\" />"));
    }

    #[test]
    fn templates_match_expected_names() {
        let enums = enum_entries();
        assert!(enums.contains("GRAPE_ORIGINAL(\"GrapeIconOriginal\""));
        assert!(enums.contains("GRAPE_SILK(\"GrapeIconSilk\""));
        assert_eq!(enums.matches("GRAPE_").count(), 9);
        assert_eq!(enums.matches("EXT_").count(), 28);
        let alias = alias_template("original", "@drawable/grape_icon_original", true);
        assert!(alias.contains("android:enabled=\"true\""));
        assert!(alias.contains("org.telegram.messenger.GrapeIconOriginal"));
        assert!(alias.contains("@drawable/grape_icon_original"));
    }
}
