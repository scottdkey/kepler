# GitHub Actions Deployment

This document describes how to configure and use GitHub Actions for automated deployment of your homelab services.

## Overview

The GitHub Actions workflow automatically:
- Builds the deployment CLI tool
- Builds and publishes Kepler Docker images to GitHub Container Registry
- Builds Kepler desktop/mobile apps for all platforms
- Creates GitHub Releases with downloadable artifacts
- Deploys services to your servers via Tailscale

## Workflow Triggers

### Automatic Triggers

The workflow runs automatically on:
- Push to `main` branch (production)
- Push to `staging` branch (staging)

### Manual Triggers

You can manually trigger deployments from the GitHub Actions UI:

1. Go to **Actions** tab in your repository
2. Select **Deploy to Servers** workflow
3. Click **Run workflow**
4. Configure:
   - **Service**: Choose what to deploy (`all`, `portainer-agents`, `traefik`, `kepler-server`, `kepler-client`)
   - **Server**: (Optional) Server name from your `SERVERS` env var (e.g., `maple`, `willow`)
   - **Branch**: Branch to deploy (`main` or `staging`)

**Example**: To redeploy Kepler server on `maple`:
- Service: `kepler-server`
- Server: `maple`
- Branch: `main`

## Required Configuration

### Repository Variables

Configure these in **Settings → Secrets and variables → Actions → Variables**:

- `BASE_DOMAIN` - Your base domain (e.g., `scottkey.me`)
- `SERVERS` - Comma-separated list of server hostnames (e.g., `willow,maple`)
- `SSH_USER` - SSH user (default: `root`)
- `TRAEFIK_SERVER` - Which server runs Traefik (must be in SERVERS list)
- `TRAEFIK_ACME_EMAIL` - Email for Let's Encrypt certificates
- `KEPLER_SERVER` - Which server runs Kepler server (optional, can be set via workflow_dispatch)

### Secrets

Configure these in **Settings → Secrets and variables → Actions → Secrets**:

- `SSH_PRIVATE_KEY` - SSH private key for server access
  - **How to get**: Copy the contents of your SSH private key (`~/.ssh/id_rsa` or your deployment key)
  - **To generate**: `ssh-keygen -t rsa -b 4096 -C 'github-actions@yourdomain.com' -f ~/.ssh/github_actions`
  - **Important**: Copy the **private** key (not the `.pub` file) to the secret
  - Ensure the corresponding public key is in `~/.ssh/authorized_keys` on your servers

- `TS_OAUTH_CLIENT_ID` - Tailscale OAuth client ID (recommended for production)
  - **How to get**: 
    1. Go to [Tailscale Admin Console](https://login.tailscale.com/admin/settings/oauth)
    2. Click "Create OAuth Client"
    3. Copy the Client ID to this secret

- `TS_OAUTH_SECRET` - Tailscale OAuth secret
  - **How to get**: 
    1. After creating the OAuth client in Tailscale Admin Console
    2. Copy the Client Secret to this secret
    3. **Important**: This is only shown once, save it immediately

- `TS_AUTHKEY` - Tailscale auth key (alternative to OAuth, simpler but less secure)
  - **How to get**:
    1. Go to [Tailscale Admin Console](https://login.tailscale.com/admin/settings/keys)
    2. Click "Generate auth key"
    3. Set expiration and tags (e.g., `tag:github-actions`)
    4. Copy the key to this secret
    5. **Note**: Use OAuth for production, auth keys for testing

## Workflow Jobs

### 1. Build Deploy CLI

Builds the Rust deployment binary used by all other jobs.

### 2. Build Kepler Docker Image

- Builds the Kepler web server Docker image
- Pushes to GitHub Container Registry (`ghcr.io`)
- Tags with branch name (e.g., `main`, `staging`)
- Available at: `ghcr.io/<your-repo>/kepler:<branch>`

### 3. Build Kepler Desktop Apps

Builds Tauri apps for:
- Linux (x86_64)
- Windows (x86_64)
- macOS (x86_64 and Apple Silicon)

### 4. Build Kepler Mobile Apps

Builds Tauri apps for:
- Android (aarch64)
- iOS (aarch64)

### 5. Release Kepler

- Creates GitHub Release with all built artifacts
- Production releases (main branch): Full releases
- Staging releases (staging branch): Pre-releases
- Version format: `vYYYY.MM.DD-prod` or `vYYYY.MM.DD-staging`

### 6. Deploy Portainer Agents

- Deploys Portainer agents to all servers in `SERVERS`
- Creates `traefik_network` on each server
- Agents listen on port 9001 for Portainer connections

### 7. Deploy Traefik

- Deploys Traefik to the server specified in `TRAEFIK_SERVER`
- Sets up SSL/TLS with Let's Encrypt
- Creates reverse proxy for all services

### 8. Deploy Kepler Server

- Deploys Kepler web server (Docker) to the server specified in `KEPLER_SERVER`
- Uses Docker image from GitHub Container Registry
- Configures Traefik labels for SSL access
- Accessible at: `https://kepler.<BASE_DOMAIN>`

## Manual Deployment Examples

### Redeploy Kepler Server on Specific Server

1. Go to Actions → Deploy to Servers
2. Click "Run workflow"
3. Set:
   - Service: `kepler-server`
   - Server: `maple` (or any server from your SERVERS list)
   - Branch: `main`

### Redeploy All Services

1. Go to Actions → Deploy to Servers
2. Click "Run workflow"
3. Set:
   - Service: `all`
   - Branch: `main`

### Deploy Only Traefik

1. Go to Actions → Deploy to Servers
2. Click "Run workflow"
3. Set:
   - Service: `traefik`
   - Branch: `main`

## Docker Image Access

The Kepler Docker image is available at:
```
ghcr.io/<your-username>/<your-repo>/kepler:<branch>
```

To pull manually:
```bash
docker pull ghcr.io/<your-username>/<your-repo>/kepler:main
```

## Server Configuration

All servers should be:
- Accessible via Tailscale using your configured domain
- Have SSH access configured
- Have Docker and Docker Compose installed
- Allow the SSH user (default: root) to run Docker commands

**Example:** If `SERVERS=willow,maple` and `BASE_DOMAIN=scottkey.me`, the workflow will deploy to:
- `willow.scottkey.me`
- `maple.scottkey.me`

## Troubleshooting

### Workflow Fails with "SSH connection failed"

- Verify `SSH_PRIVATE_KEY` secret is set correctly
- Check that the public key is in `~/.ssh/authorized_keys` on the server
- Test manually: `ssh root@<server>`

### Docker Image Not Found

- Ensure `build-kepler-docker` job completed successfully
- Check GitHub Container Registry for the image
- Verify image tag matches your branch name

### Server Not Found Error

- Verify the server name exists in your `SERVERS` variable
- Check that `SERVERS` is set in repository variables
- For manual deployments, ensure the server name matches exactly
