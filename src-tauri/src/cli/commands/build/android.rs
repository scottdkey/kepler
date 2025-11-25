// Android build functions
use crate::commands::build::utils::find_project_root;
use crate::utils::{
    binaries::APP_BINARY_NAME, get_default_timeout, spawn_and_wait_with_timeout,
    wait_for_process_with_timeout,
};
use anyhow::{Context, Result};
use colored::*;
use tokio::process::Command;
use tracing::warn;

/// Build Android app
/// If push is true, uploads to Play Store beta
pub async fn build_android(release: bool, push: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Android app ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;
    let profile = if release { "release" } else { "debug" };
    // Android builds create APK/AAB in gen/android/app/build/outputs/
    // The binary is also available at target/aarch64-linux-android/{profile}/kepler-app
    let android_target = "aarch64-linux-android";
    let binary_path = project_root
        .join("src-tauri")
        .join("target")
        .join(android_target)
        .join(profile)
        .join(APP_BINARY_NAME);
    // Tauri builds universal APKs/AABs (for all architectures)
    let apk_name = if release {
        "app-universal-release-unsigned.apk"
    } else {
        "app-universal-debug.apk"
    };
    let aab_name = if release {
        "app-universal-release.aab"
    } else {
        "app-universal-debug.aab"
    };

    // Check universal output locations first (Tauri's default)
    let apk_paths = vec![
        project_root
            .join("src-tauri")
            .join("gen")
            .join("android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk")
            .join("universal")
            .join(if release { "release" } else { "debug" })
            .join(apk_name),
        // Also check per-ABI locations
        project_root
            .join("src-tauri")
            .join("gen")
            .join("android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk")
            .join(if release { "release" } else { "debug" })
            .join(if release {
                "app-release.apk"
            } else {
                "app-debug.apk"
            }),
    ];

    let aab_paths = vec![
        project_root
            .join("src-tauri")
            .join("gen")
            .join("android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("bundle")
            .join(if release {
                "universalRelease"
            } else {
                "universalDebug"
            })
            .join(aab_name),
        // Also check per-ABI locations
        project_root
            .join("src-tauri")
            .join("gen")
            .join("android")
            .join("app")
            .join("build")
            .join("outputs")
            .join("bundle")
            .join(if release { "release" } else { "debug" })
            .join(if release {
                "app-release.aab"
            } else {
                "app-debug.aab"
            }),
    ];

    let apk_path = apk_paths.iter().find(|p| p.exists()).cloned();
    let aab_path = aab_paths.iter().find(|p| p.exists()).cloned();

    // Use npx tauri android build - this is the correct command for Android builds
    // It supports APK/AAB bundling and builds in release mode by default
    // Use --debug for debug builds, --apk true and --aab true for bundles
    let npm_cmd = if cfg!(windows) { "npx.cmd" } else { "npx" };
    let mut cmd = Command::new(npm_cmd);
    cmd.arg("tauri").arg("android").arg("build");

    if !release {
        cmd.arg("--debug");
    }

    // Build APKs and AABs (these are boolean flags, not options with values)
    cmd.arg("--apk");
    cmd.arg("--aab");

    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::piped()); // Capture stderr to check for bundling errors

    // Setup Android NDK environment
    crate::commands::dev::android::setup_android_ndk_env(&mut cmd)?;

    let mut child = cmd
        .spawn()
        .context("Failed to spawn npx tauri build android")?;

    // Read stderr in background to check for bundling errors
    let stderr_handle = child.stderr.take();
    let stderr_task = tokio::spawn(async move {
        if let Some(mut stderr) = stderr_handle {
            use tokio::io::AsyncReadExt;
            let mut stderr_str = String::new();
            let _ = stderr.read_to_string(&mut stderr_str).await;
            stderr_str
        } else {
            String::new()
        }
    });

    let status = wait_for_process_with_timeout(
        child,
        "npx tauri android build",
        get_default_timeout("build"),
    )
    .await?;

    let stderr_output = stderr_task.await.unwrap_or_default();

    // Check if the build artifacts were created
    let binary_exists = binary_path.exists();
    let apk_exists = apk_path.as_ref().map(|p| p.exists()).unwrap_or(false);
    let aab_exists = aab_path.as_ref().map(|p| p.exists()).unwrap_or(false);

    if !status.success() && !binary_exists {
        // Build failed and no binary was created - this is a real failure
        if !stderr_output.is_empty() {
            eprintln!("Build stderr output:\n{}", stderr_output);
        }

        anyhow::bail!(
            "Android build failed. Check the output above for errors.\nStderr: {}",
            if stderr_output.is_empty() {
                "No stderr output"
            } else {
                &stderr_output
            }
        );
    }

    // Build succeeded or binary was created - check what was created
    if apk_exists || aab_exists {
        println!("{}", "✓ Android app built successfully".green());
        if let Some(ref apk) = apk_path {
            if apk.exists() {
                println!("{}", format!("  APK: {}", apk.display()).cyan());
            }
        }
        if let Some(ref aab) = aab_path {
            if aab.exists() {
                println!("{}", format!("  AAB: {}", aab.display()).cyan());
            }
        }
    } else if binary_exists {
        println!(
            "{}",
            format!(
                "✓ Android binary built successfully at: {}",
                binary_path.display()
            )
            .green()
        );

        // Print stderr if bundles weren't created to help debug
        if !stderr_output.is_empty()
            && (stderr_output.contains("error") || stderr_output.contains("failed"))
        {
            eprintln!("Build stderr output:\n{}", stderr_output);
        }

        // Check alternative APK/AAB locations (including universal builds)
        let alt_apk_paths = vec![
            // Universal APK (Tauri's default)
            project_root
                .join("src-tauri")
                .join("gen")
                .join("android")
                .join("app")
                .join("build")
                .join("outputs")
                .join("apk")
                .join("universal")
                .join(if release { "release" } else { "debug" })
                .join(if release {
                    "app-universal-release-unsigned.apk"
                } else {
                    "app-universal-debug.apk"
                }),
            // Per-ABI APK
            project_root
                .join("src-tauri")
                .join("gen")
                .join("android")
                .join("app")
                .join("build")
                .join("outputs")
                .join("apk")
                .join(if release { "release" } else { "debug" })
                .join(if release {
                    "app-release.apk"
                } else {
                    "app-debug.apk"
                }),
        ];

        let alt_aab_paths = vec![
            // Universal AAB (Tauri's default)
            project_root
                .join("src-tauri")
                .join("gen")
                .join("android")
                .join("app")
                .join("build")
                .join("outputs")
                .join("bundle")
                .join(if release {
                    "universalRelease"
                } else {
                    "universalDebug"
                })
                .join(if release {
                    "app-universal-release.aab"
                } else {
                    "app-universal-debug.aab"
                }),
            // Per-ABI AAB
            project_root
                .join("src-tauri")
                .join("gen")
                .join("android")
                .join("app")
                .join("build")
                .join("outputs")
                .join("bundle")
                .join(if release { "release" } else { "debug" })
                .join(if release {
                    "app-release.aab"
                } else {
                    "app-debug.aab"
                }),
        ];

        let mut found_alt = false;
        for alt_path in alt_apk_paths.iter().chain(alt_aab_paths.iter()) {
            if alt_path.exists() {
                println!("{}", format!("  Found: {}", alt_path.display()).cyan());
                found_alt = true;
            }
        }

        if !found_alt {
            println!(
                "{}",
                "⚠ Note: APK/AAB files were not created. Check build output for details.".yellow()
            );
            if let Some(ref apk) = apk_path {
                println!(
                    "{}",
                    format!("  Expected APK at: {}", apk.display()).dimmed()
                );
            }
            if let Some(ref aab) = aab_path {
                println!(
                    "{}",
                    format!("  Expected AAB at: {}", aab.display()).dimmed()
                );
            }
        }
    } else {
        warn!(
            target: "build",
            "Android build reported success but no output files found"
        );
        println!(
            "{}",
            "⚠ Build completed but expected output files not found.".yellow()
        );
    }

    // Push to Play Store beta if requested
    if push {
        push_to_play_store(&project_root, release, &aab_path).await?;
    }

    Ok(())
}

/// Push Android app to Play Store beta
async fn push_to_play_store(
    project_root: &std::path::Path,
    release: bool,
    aab_path: &Option<std::path::PathBuf>,
) -> Result<()> {
    use anyhow::Context;
    use tokio::process::Command;

    if !release {
        anyhow::bail!("Play Store upload requires a release build. Use --release flag.");
    }

    println!("{}", "Uploading to Play Store beta...".yellow());

    // Find the AAB file
    let aab_file = aab_path
        .as_ref()
        .and_then(|p| if p.exists() { Some(p) } else { None })
        .ok_or_else(|| {
            anyhow::anyhow!(
                "AAB file not found. Play Store requires an AAB (Android App Bundle) file."
            )
        })?;

    println!("{}", format!("  Found AAB: {}", aab_file.display()).cyan());

    // Get Google Play credentials from environment
    // Required: GOOGLE_PLAY_SERVICE_ACCOUNT_JSON (path to service account JSON file)
    let service_account_path = std::env::var("GOOGLE_PLAY_SERVICE_ACCOUNT_JSON")
        .context("GOOGLE_PLAY_SERVICE_ACCOUNT_JSON environment variable not set")?;

    // Get package name from tauri.conf.json
    let tauri_conf_path = project_root.join("src-tauri").join("tauri.conf.json");
    let tauri_conf: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&tauri_conf_path).context("Failed to read tauri.conf.json")?,
    )
    .context("Failed to parse tauri.conf.json")?;

    let package_name = tauri_conf
        .get("identifier")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("identifier not found in tauri.conf.json"))?;

    // Use fastlane supply or gcloud to upload
    // Check if fastlane is available first
    let use_fastlane = which::which("fastlane").is_ok();

    if use_fastlane {
        // Use fastlane supply
        println!("{}", "Using fastlane supply to upload...".cyan());
        let mut supply_cmd = Command::new("fastlane");
        supply_cmd
            .arg("supply")
            .arg("--aab")
            .arg(aab_file)
            .arg("--package_name")
            .arg(package_name)
            .arg("--json_key")
            .arg(&service_account_path)
            .arg("--track")
            .arg("beta");

        supply_cmd.stdout(std::process::Stdio::inherit());
        supply_cmd.stderr(std::process::Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                supply_cmd.pre_exec(|| Ok(()));
            }
        }

        let status = spawn_and_wait_with_timeout(
            supply_cmd,
            "fastlane supply",
            get_default_timeout("upload"),
        )
        .await?;

        if !status.success() {
            anyhow::bail!("Play Store upload failed");
        }
    } else {
        // Use gcloud (Google Cloud SDK)
        println!("{}", "Using gcloud to upload...".cyan());
        println!(
            "{}",
            "  Note: Install fastlane for better Play Store integration".yellow()
        );

        // Use gcloud app distribution or play store API
        // This requires the Google Play Developer API to be enabled
        let mut gcloud_cmd = Command::new("gcloud");
        gcloud_cmd
            .arg("auth")
            .arg("activate-service-account")
            .arg("--key-file")
            .arg(&service_account_path);

        gcloud_cmd.stdout(std::process::Stdio::inherit());
        gcloud_cmd.stderr(std::process::Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                gcloud_cmd.pre_exec(|| Ok(()));
            }
        }

        let status =
            spawn_and_wait_with_timeout(gcloud_cmd, "gcloud auth", get_default_timeout("upload"))
                .await?;

        if !status.success() {
            anyhow::bail!("Failed to authenticate with Google Play");
        }

        // Upload using Google Play Developer API
        // This would require additional setup with the Play Console API
        println!(
            "{}",
            "⚠ gcloud upload not fully implemented. Please use fastlane or upload manually via Play Console.".yellow()
        );
        println!("{}", format!("  AAB file: {}", aab_file.display()).cyan());
        return Ok(());
    }

    println!(
        "{}",
        "✓ App uploaded to Play Store beta successfully".green()
    );
    Ok(())
}
