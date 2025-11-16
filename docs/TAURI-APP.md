# Kepler Tauri App Deployment

The homelab includes Kepler, a Tauri application with a React frontend that can be deployed to any server in your infrastructure.

## Overview

The Tauri app is a desktop application that provides a GUI for managing your homelab. It's built with:
- **Frontend**: Svelte + TypeScript + Vite
- **Backend**: Rust (Tauri)
- **Deployment**: Automated via the `kepler` CLI tool

## Prerequisites

### Development Machine

- Node.js and npm
- Rust toolchain
- Tauri CLI: `npm install -g @tauri-apps/cli`
- Linux target for cross-compilation (if building on macOS/Windows):
  ```bash
  rustup target add x86_64-unknown-linux-gnu
  ```

### Target Server

- Linux (x86_64)
- systemd (for service management)
- SSH access configured

## Development

### Setup

```bash
cd .
npm install
```

### Run in Development Mode

```bash
npm run tauri dev
```

This will:
1. Start the Vite dev server for the React frontend
2. Build and run the Tauri app
3. Hot-reload on changes

### Build Locally

```bash
# Build for Linux
npm run tauri build -- --target x86_64-unknown-linux-gnu
```

The built binary will be at:
```
src-tauri/target/x86_64-unknown-linux-gnu/release/kepler
```

## Deployment

### Deploy to a Server

```bash
kepler deploy kepler-client <server-name>
```

Example:
```bash
kepler deploy kepler-client maple
```

### What Happens During Deployment

1. **Build**: The Tauri app is built for Linux (x86_64-unknown-linux-gnu)
2. **Copy**: The binary is copied to `/opt/homelab-app/homelab-app` on the target server
3. **Service**: A systemd service is created at `/etc/systemd/system/homelab-app.service`
4. **Start**: The service is enabled and started

### Managing the Service

After deployment, you can manage the service on the server:

```bash
# Check status
ssh root@<server> 'systemctl status homelab-app'

# View logs
ssh root@<server> 'journalctl -u homelab-app -f'

# Restart
ssh root@<server> 'systemctl restart homelab-app'

# Stop
ssh root@<server> 'systemctl stop homelab-app'
```

## Project Structure

```
.
├── src/                 # React frontend
│   ├── App.tsx         # Main React component
│   ├── main.tsx        # React entry point
│   └── styles.css      # Styles
├── src-tauri/          # Rust backend
│   ├── src/
│   │   └── main.rs     # Tauri entry point
│   ├── Cargo.toml      # Rust dependencies
│   ├── tauri.conf.json # Tauri configuration
│   └── build.rs        # Build script
├── package.json        # Node.js dependencies
├── vite.config.ts      # Vite configuration
└── tsconfig.json       # TypeScript configuration
```

## Customization

### Update the App

Edit the Svelte components in `src/` and the Rust backend in `src-tauri/src/`.

### Change App Name

Update `src-tauri/tauri.conf.json`:
```json
{
  "package": {
    "productName": "Your App Name"
  }
}
```

### Add Tauri Commands

1. Add Rust functions in `src-tauri/src/main.rs`:
```rust
#[tauri::command]
fn my_command() -> String {
    "Hello from Rust!".to_string()
}
```

2. Register in the Tauri builder:
```rust
tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![my_command])
    .run(tauri::generate_context!())
```

3. Call from React:
```typescript
import { invoke } from '@tauri-apps/api/tauri';

const result = await invoke('my_command');
```

## Troubleshooting

### Build Fails

- Ensure all dependencies are installed: `npm install` in the project root
- Check Rust toolchain: `rustc --version`
- Install Linux target: `rustup target add x86_64-unknown-linux-gnu`

### Service Won't Start

- Check logs: `journalctl -u homelab-app -n 50`
- Verify binary exists: `ls -la /opt/homelab-app/homelab-app`
- Check permissions: `chmod +x /opt/homelab-app/homelab-app`

### App Crashes

- Check systemd logs for errors
- Verify the server has a display/X server if the app requires GUI
- For headless servers, consider running with Xvfb or as a web service instead

## Next Steps

- Add more features to the React frontend
- Implement Tauri commands for homelab management
- Add authentication/authorization
- Integrate with your existing homelab services

