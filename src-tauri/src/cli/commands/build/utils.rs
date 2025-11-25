// Shared utility functions for build commands
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::Colorize;
use std::path::PathBuf;
use tokio::process::Command;

/// Find project root directory
pub fn find_project_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;

    loop {
        if current.join("src-tauri").exists()
            && current.join("src-tauri").join("Cargo.toml").exists()
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    anyhow::bail!("Could not find project root. Make sure you're in the kepler project directory.");
}

/// Check if a Rust target is installed, and install it if not
pub async fn ensure_rust_target(target: &str) -> Result<()> {
    // Check if target is installed
    let mut check_cmd = Command::new("rustup");
    check_cmd.arg("target").arg("list").arg("--installed");
    check_cmd.stdout(std::process::Stdio::piped());
    check_cmd.stderr(std::process::Stdio::piped());

    let output = check_cmd
        .output()
        .await
        .context("Failed to run rustup target list")?;
    let installed_targets = String::from_utf8_lossy(&output.stdout);

    if installed_targets.lines().any(|line| line.trim() == target) {
        // Target is already installed
        return Ok(());
    }

    // Target is not installed, install it
    println!(
        "{}",
        format!("Installing Rust target: {}...", target).yellow()
    );

    let mut install_cmd = Command::new("rustup");
    install_cmd.arg("target").arg("add").arg(target);
    install_cmd.stdout(std::process::Stdio::inherit());
    install_cmd.stderr(std::process::Stdio::inherit());

    let status = spawn_and_wait_with_timeout(
        install_cmd,
        &format!("rustup target add {}", target),
        get_default_timeout("build"),
    )
    .await?;

    if !status.success() {
        anyhow::bail!("Failed to install Rust target: {}", target);
    }

    println!("{}", format!("✓ Rust target {} installed", target).green());
    Ok(())
}

/// Get git commit hash
pub fn get_git_commit_hash(project_root: &PathBuf) -> Result<String> {
    use std::process::Command as StdCommand;

    let output = StdCommand::new("git")
        .arg("rev-parse")
        .arg("--short")
        .arg("HEAD")
        .current_dir(project_root)
        .output()
        .context("Failed to get git commit hash. Make sure you're in a git repository.")?;

    if !output.status.success() {
        anyhow::bail!("Failed to get git commit hash");
    }

    let hash = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if hash.is_empty() {
        anyhow::bail!("Git commit hash is empty");
    }

    Ok(hash)
}

/// Get GitHub repository owner and name
pub fn get_github_repo_info(project_root: &PathBuf) -> Result<(String, String)> {
    use std::process::Command as StdCommand;

    // Try environment variable first
    if let Ok(repo) = std::env::var("GITHUB_REPOSITORY") {
        let parts: Vec<&str> = repo.split('/').collect();
        if parts.len() == 2 {
            return Ok((parts[0].to_string(), parts[1].to_string()));
        }
    }

    // Try to detect from git remote
    let output = StdCommand::new("git")
        .arg("remote")
        .arg("get-url")
        .arg("origin")
        .current_dir(project_root)
        .output()
        .context("Failed to get git remote URL")?;

    if !output.status.success() {
        anyhow::bail!("Failed to get git remote URL");
    }

    let url = String::from_utf8_lossy(&output.stdout);
    let url = url.trim();

    // Extract from git@github.com:owner/repo.git or https://github.com/owner/repo.git
    let repo_part = url
        .strip_prefix("git@github.com:")
        .or_else(|| url.strip_prefix("https://github.com/"))
        .or_else(|| url.strip_prefix("http://github.com/"))
        .context("Could not parse GitHub repository URL")?;

    let repo = repo_part.trim_end_matches(".git").trim();
    let parts: Vec<&str> = repo.split('/').collect();

    if parts.len() != 2 {
        anyhow::bail!("Invalid repository format. Expected 'owner/repo'");
    }

    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Wrap SVG content in a rounded rectangle with drop shadow (Apple-style)
fn wrap_svg_with_apple_style(svg_content: &str) -> String {
    // Parse the viewBox from the original SVG
    let viewbox = if let Some(start) = svg_content.find("viewBox=\"") {
        if let Some(end) = svg_content[start + 9..].find("\"") {
            &svg_content[start + 9..start + 9 + end]
        } else {
            "0 0 256 256"
        }
    } else {
        "0 0 256 256"
    };

    let parts: Vec<&str> = viewbox.split_whitespace().collect();
    let width = parts
        .get(2)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(256.0);
    let height = parts
        .get(3)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(256.0);

    // Extract the content between <svg> tags (everything except the opening/closing tags)
    let content_start = svg_content.find('>').map(|i| i + 1).unwrap_or(0);
    let content_end = svg_content.rfind("</svg>").unwrap_or(svg_content.len());
    let inner_content = &svg_content[content_start..content_end];

    // Calculate rounded corner radius (typically 22% of size for Apple icons)
    let corner_radius = (width * 0.22).min(height * 0.22);

    // Create the wrapped SVG with rounded rectangle and drop shadow
    // Use string replacement to avoid format! issues with nested braces
    let width_str = width.to_string();
    let height_str = height.to_string();
    let radius_str = corner_radius.to_string();

    // Build the SVG string with placeholders, then replace them
    // Use raw string literal to avoid format! macro issues
    let svg_template = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEWBOX}" width="{WIDTH}" height="{HEIGHT}">
  <defs>
    <!-- Drop shadow filter for Apple-style icon -->
    <filter id="appleShadow" x="-50%" y="-50%" width="200%" height="200%">
      <feGaussianBlur in="SourceAlpha" stdDeviation="8"/>
      <feOffset dx="0" dy="4" result="offsetblur"/>
      <feComponentTransfer>
        <feFuncA type="linear" slope="0.4"/>
      </feComponentTransfer>
      <feMerge>
        <feMergeNode/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>
    
    <!-- Clip path for rounded rectangle -->
    <clipPath id="roundedRect">
      <rect x="0" y="0" width="{WIDTH}" height="{HEIGHT}" rx="{RADIUS}" ry="{RADIUS}"/>
    </clipPath>
  </defs>
  
  <!-- Drop shadow (rendered separately) -->
  <rect x="0" y="0" width="{WIDTH}" height="{HEIGHT}" rx="{RADIUS}" ry="{RADIUS}" fill="{SHADOW_COLOR}" opacity="0.3" filter="url({SHADOW_FILTER})"/>
  
  <!-- Rounded rectangle background with content clipped -->
  <g clip-path="url({CLIP_PATH})">
    {CONTENT}
  </g>
</svg>"#;

    svg_template
        .replace("{VIEWBOX}", viewbox)
        .replace("{WIDTH}", &width_str)
        .replace("{HEIGHT}", &height_str)
        .replace("{RADIUS}", &radius_str)
        .replace("{SHADOW_COLOR}", "#000000")
        .replace("{SHADOW_FILTER}", "#appleShadow")
        .replace("{CLIP_PATH}", "#roundedRect")
        .replace("{CONTENT}", inner_content)
}

/// Generate all icon formats from the base SVG icon
/// This should be called before every build to ensure icons are up to date
/// Uses resvg CLI tool (Rust-native, no Python dependencies)
pub async fn generate_icons(project_root: &PathBuf) -> Result<()> {
    use std::process::Command as StdCommand;

    let icons_dir = project_root.join("src-tauri").join("icons");
    let svg_icon = icons_dir.join("icon.svg");

    // Skip if icons directory doesn't exist
    if !icons_dir.exists() {
        return Ok(());
    }

    // Skip if SVG doesn't exist (icons might already be generated)
    if !svg_icon.exists() {
        return Ok(());
    }

    println!("{}", "Generating icons from SVG...".yellow());

    // Read the original SVG
    let svg_content = std::fs::read_to_string(&svg_icon).context("Failed to read icon.svg")?;

    // Wrap it with Apple-style rounded rectangle and drop shadow
    let wrapped_svg = wrap_svg_with_apple_style(&svg_content);

    // Write to a temporary SVG file for icon generation
    let temp_svg = icons_dir.join("icon_apple_style.svg");
    std::fs::write(&temp_svg, wrapped_svg).context("Failed to write temporary Apple-style SVG")?;

    // Check if resvg is installed
    let resvg_check = StdCommand::new("resvg").arg("--version").output();

    if resvg_check.is_err() || !resvg_check.as_ref().unwrap().status.success() {
        eprintln!("{}", "⚠ resvg not found. Installing...".yellow());
        eprintln!("{}", "  Install with: cargo install resvg".cyan());

        // Try to install resvg
        let mut install_cmd = Command::new("cargo");
        install_cmd.arg("install").arg("resvg");
        install_cmd.stdout(std::process::Stdio::inherit());
        install_cmd.stderr(std::process::Stdio::inherit());

        let status = spawn_and_wait_with_timeout(
            install_cmd,
            "cargo install resvg",
            get_default_timeout("build"),
        )
        .await
        .context("Failed to install resvg")?;

        if !status.success() {
            eprintln!(
                "{}",
                "⚠ Failed to install resvg, but continuing build...".yellow()
            );
            eprintln!("{}", "  Install manually: cargo install resvg".cyan());
            return Ok(());
        }
    }

    // Generate PNG icons at various sizes
    let sizes = vec![
        (32, 32, "32x32.png"),
        (128, 128, "128x128.png"),
        (256, 256, "256x256.png"),
        (256, 256, "128x128@2x.png"),
        (512, 512, "256x256@2x.png"),
    ];

    for (width, height, filename) in sizes {
        let output_path = icons_dir.join(filename);
        let mut resvg_cmd = Command::new("resvg");
        resvg_cmd
            .arg(&temp_svg)  // Use the Apple-style wrapped SVG
            .arg(&output_path)
            .arg("--width")
            .arg(width.to_string())
            .arg("--height")
            .arg(height.to_string());
        resvg_cmd.current_dir(&icons_dir);
        resvg_cmd.stdout(std::process::Stdio::inherit());
        resvg_cmd.stderr(std::process::Stdio::inherit());

        let status = spawn_and_wait_with_timeout(
            resvg_cmd,
            &format!("resvg {}", filename),
            get_default_timeout("build"),
        )
        .await
        .context(format!("Failed to generate {}", filename))?;

        if status.success() {
            println!("  ✓ Generated {} ({}x{})", filename, width, height);
        } else {
            eprintln!("  ⚠ Failed to generate {}", filename);
        }
    }

    // Generate icon.ico (Windows) using ico crate
    let png_256 = icons_dir.join("256x256.png");
    if png_256.exists() {
        generate_ico_from_png(&icons_dir, &png_256).await?;
    }

    // Generate icon.icns (macOS) using iconutil
    #[cfg(target_os = "macos")]
    {
        generate_icns_from_svg(&icons_dir, &temp_svg).await?;
    }

    // Clean up temporary SVG file
    let _ = std::fs::remove_file(&temp_svg);

    println!("{}", "✓ Icons generated successfully".green());
    Ok(())
}

/// Generate ICO file from PNG using ico crate
async fn generate_ico_from_png(icons_dir: &PathBuf, png_path: &PathBuf) -> Result<()> {
    use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
    use std::fs::File;

    let img = image::open(png_path)
        .with_context(|| format!("Failed to open PNG: {}", png_path.display()))?;

    let mut icon_dir = IconDir::new(ResourceType::Icon);
    let sizes = vec![16, 32, 48, 64, 128, 256];

    for size in sizes {
        let resized = img.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        let rgba = resized.to_rgba8();
        let (width, height) = rgba.dimensions();

        let icon_image = IconImage::from_rgba_data(width, height, rgba.into_raw());
        let entry = IconDirEntry::encode(&icon_image).map_err(|e| {
            anyhow::anyhow!("Failed to encode icon image {}x{}: {}", width, height, e)
        })?;
        icon_dir.add_entry(entry);
    }

    let ico_path = icons_dir.join("icon.ico");
    let file = File::create(&ico_path)
        .with_context(|| format!("Failed to create ICO file: {}", ico_path.display()))?;
    icon_dir
        .write(file)
        .with_context(|| format!("Failed to write ICO file: {}", ico_path.display()))?;

    println!("  ✓ Generated icon.ico (Windows)");
    Ok(())
}

/// Generate ICNS file from SVG using resvg and iconutil
#[cfg(target_os = "macos")]
async fn generate_icns_from_svg(icons_dir: &PathBuf, svg_path: &PathBuf) -> Result<()> {
    use std::process::Command as StdCommand;

    let iconset_dir = icons_dir.join("icon.iconset");
    if iconset_dir.exists() {
        std::fs::remove_dir_all(&iconset_dir)?;
    }
    std::fs::create_dir_all(&iconset_dir)?;

    let icns_sizes = vec![
        (16, "icon_16x16.png"),
        (32, "icon_16x16@2x.png"),
        (32, "icon_32x32.png"),
        (64, "icon_32x32@2x.png"),
        (128, "icon_128x128.png"),
        (256, "icon_128x128@2x.png"),
        (256, "icon_256x256.png"),
        (512, "icon_256x256@2x.png"),
        (512, "icon_512x512.png"),
        (1024, "icon_512x512@2x.png"),
    ];

    for (size, filename) in icns_sizes {
        let output_path = iconset_dir.join(filename);
        let mut resvg_cmd = Command::new("resvg");
        resvg_cmd
            .arg(svg_path)
            .arg(&output_path)
            .arg("--width")
            .arg(size.to_string())
            .arg("--height")
            .arg(size.to_string());
        resvg_cmd.current_dir(&icons_dir);
        resvg_cmd.stdout(std::process::Stdio::inherit());
        resvg_cmd.stderr(std::process::Stdio::inherit());

        spawn_and_wait_with_timeout(
            resvg_cmd,
            &format!("resvg {}", filename),
            get_default_timeout("build"),
        )
        .await
        .context(format!("Failed to generate {}", filename))?;
    }

    let icns_path = icons_dir.join("icon.icns");
    let status = StdCommand::new("iconutil")
        .arg("-c")
        .arg("icns")
        .arg(&iconset_dir)
        .arg("-o")
        .arg(&icns_path)
        .status()
        .context("Failed to run iconutil")?;

    if !status.success() {
        anyhow::bail!(
            "iconutil failed with exit code: {}",
            status.code().unwrap_or(-1)
        );
    }

    std::fs::remove_dir_all(&iconset_dir)?;
    println!("  ✓ Generated icon.icns (macOS)");
    Ok(())
}
