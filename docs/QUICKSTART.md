# Quick Start Guide

Get your homelab services deployed in 5 minutes.

## Step 0: Build the Kepler CLI

First, build the Kepler CLI tool:

```bash
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features
```

The binary will be at `src-tauri/target/release/kepler`. Or install globally with `make install-global` to use `kepler` from anywhere.

## Step 1: Configure Environment

Copy the environment template and edit with your values:

```bash
cp .env.example .env
nano .env
```

**Required configuration:**
- `BASE_DOMAIN` - Your base domain (e.g., `scottkey.me`)
- `SERVERS` - Comma-separated list of server hostnames (e.g., `server1,server2,server3`)
- `TRAEFIK_SERVER` - Which server runs Traefik (must be in SERVERS list)
- `TRAEFIK_ACME_EMAIL` - Email for Let's Encrypt certificates

**Example:**
```bash
BASE_DOMAIN=scottkey.me
SERVERS=server1,server2,server3
TRAEFIK_SERVER=server1
TRAEFIK_ACME_EMAIL=admin@scottkey.me
SSH_USER=root
```

See [Configuration Reference](CONFIGURATION.md) for all available options.

## Step 2: Configure Tailscale DNS

Your custom domains need to resolve to Tailscale IPs.

### Quick Setup (Recommended)

DNS is configured automatically during deployment. The `kepler deploy` commands will set up DNS records via AdGuard Home if configured.

### Find Tailscale IPs

On each server, run:
```bash
tailscale ip -4
```

Or check the [Tailscale Admin Console](https://login.tailscale.com/admin/machines) under **Machines**.

### Alternative: Configure in Tailscale Admin Console

1. Go to [Tailscale Admin Console](https://login.tailscale.com/admin/dns)
2. Navigate to **DNS** → **Nameservers**
3. Add custom DNS records pointing to your Tailscale IPs

See [Tailscale DNS Setup](TAILSCALE-DNS.md) for detailed options.

## Step 3: Test Connectivity

Run the connectivity test:
```bash
kepler test
```

This will test:
- DNS resolution for all servers
- Network reachability
- SSH access

## Step 4: Deploy Services

Deploy services using the kepler command:
```bash
# Deploy everything
kepler deploy all

# Or deploy specific services
kepler deploy traefik
kepler deploy portainer-agent <server-name>
kepler deploy portainer-agent all
```

The commands automatically:
1. Load configuration from `.env`
2. Detect environment (local vs CI/CD)
3. Deploy services to configured servers

### Deployment Commands

**Deploy All Services:**
```bash
kepler deploy all
```
Deploys Portainer agents to all servers, then Traefik.

**Deploy Portainer Agents:**
```bash
kepler deploy portainer-agent all        # All servers
kepler deploy portainer-agent server1    # Specific server
kepler deploy portainer-agent server2    # Another server
```

**Deploy Traefik:**
```bash
kepler deploy traefik
```
Deploys to the server specified in `TRAEFIK_SERVER`.

## Step 5: Configure Traefik (if deploying Traefik)

Before deploying Traefik, create `/root/traefik.env` on the Traefik server:

```bash
# SSH to Traefik server
ssh root@<traefik-server>.<your-domain>

# Create the env file
cat > /root/traefik.env << EOF
ACME_EMAIL=admin@scottkey.me
TRAEFIK_DASHBOARD_AUTH=admin:$$apr1$$...  # Optional - see TRAEFIK.md
EOF
```

Or copy from the example:
```bash
cp traefik.env.example /root/traefik.env
nano /root/traefik.env  # Edit with your values
```

**Note**: The `traefik.env.example` file is in the project root directory.

## Step 6: Verify Deployment

After deployment, verify services are running:

```bash
# On each server
ssh root@<server>.<your-domain> "docker ps"
```

## Troubleshooting

### DNS Not Resolving

1. Ensure AdGuard Home is configured in your `.env` file (see [AdGuard Home Setup](ADGUARD-HOME.md))
2. Or configure in Tailscale Admin Console
3. Flush DNS cache: `sudo dscacheutil -flushcache` (macOS)

### SSH Connection Issues

1. Ensure SSH keys are set up
2. Test manually: `ssh ${SSH_USER}@<server>.<your-domain>`
3. Check Tailscale connectivity: `ping <server>.<your-domain>`

### Services Not Starting

1. Check Docker is running: `docker ps`
2. Check logs: `docker logs <container-name>`
3. Verify network exists: `docker network ls | grep traefik`

## Next Steps

Once local testing is successful:
1. Push to GitHub to trigger automated deployment
2. Configure local network DNS (see [Traefik Setup](TRAEFIK.md))
3. Access services at `https://service.<your-domain>`

## Files Reference

- `src-tauri/` - Rust CLI implementation (build with `cargo build --release --bin kepler --features cli --no-default-features`)
- `compose-files/` - Docker Compose configuration files
- `.env.example` - Environment variable template
- [Configuration Reference](CONFIGURATION.md) - Complete env var reference
- [Tailscale DNS Setup](TAILSCALE-DNS.md) - Detailed DNS configuration
- [Traefik Setup](TRAEFIK.md) - Traefik configuration
- [Rust Implementation](RUST.md) - Building and developing the Rust CLI

## Environment Variables

All configuration is done through environment variables. See [Configuration Reference](CONFIGURATION.md) for a complete list of variables.
