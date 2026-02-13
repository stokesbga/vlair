use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let host_binary = env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("vlair-native-host")
        .to_string_lossy()
        .to_string();

    println!("Vlair Native Messaging Host Installer");
    println!("Host binary: {host_binary}");

    install_chrome(&host_binary);
    install_firefox(&host_binary);

    println!("\nInstallation complete!");
}

fn install_chrome(host_binary: &str) {
    let manifest = serde_json::json!({
        "name": "com.vlair.host",
        "description": "Vlair Password Manager Native Host",
        "path": host_binary,
        "type": "stdio",
        "allowed_origins": [
            "chrome-extension://EXTENSION_ID_HERE/"
        ]
    });

    let dir = if cfg!(target_os = "linux") {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("google-chrome")
            .join("NativeMessagingHosts")
    } else if cfg!(target_os = "macos") {
        PathBuf::from(env::var("HOME").unwrap_or_default())
            .join("Library/Application Support/Google/Chrome/NativeMessagingHosts")
    } else {
        eprintln!("Chrome: Windows registry installation not yet supported. Manual setup required.");
        return;
    };

    if let Err(e) = install_manifest(&dir, "com.vlair.host.json", &manifest) {
        eprintln!("Chrome install failed: {e}");
    } else {
        println!("Chrome manifest installed to: {}", dir.display());
    }
}

fn install_firefox(host_binary: &str) {
    let manifest = serde_json::json!({
        "name": "com.vlair.host",
        "description": "Vlair Password Manager Native Host",
        "path": host_binary,
        "type": "stdio",
        "allowed_extensions": [
            "vlair@vlair.dev"
        ]
    });

    let dir = if cfg!(target_os = "linux") {
        PathBuf::from(env::var("HOME").unwrap_or_default())
            .join(".mozilla")
            .join("native-messaging-hosts")
    } else if cfg!(target_os = "macos") {
        PathBuf::from(env::var("HOME").unwrap_or_default())
            .join("Library/Application Support/Mozilla/NativeMessagingHosts")
    } else {
        eprintln!("Firefox: Windows registry installation not yet supported. Manual setup required.");
        return;
    };

    if let Err(e) = install_manifest(&dir, "com.vlair.host.json", &manifest) {
        eprintln!("Firefox install failed: {e}");
    } else {
        println!("Firefox manifest installed to: {}", dir.display());
    }
}

fn install_manifest(
    dir: &PathBuf,
    filename: &str,
    manifest: &serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    let path = dir.join(filename);
    let json = serde_json::to_string_pretty(manifest)?;
    fs::write(&path, json)?;
    Ok(())
}
