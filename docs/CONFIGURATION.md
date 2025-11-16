# Configuration Reference

Complete reference for all environment variables used in the deploy system.

## Overview

All configuration is done through environment variables, loaded from:
- **Local**: `.env` file (not committed to git)
- **CI/CD**: GitHub Actions variables and secrets

## Required Variables

| Variable             | Description                              | Example                   | Default                |
| -------------------- | ---------------------------------------- | ------------------------- | ---------------------- |
| `BASE_DOMAIN`        | Base domain for all services             | `scottkey.me`             | `scottkey.me`          |
| `SERVERS`            | Comma-separated list of server hostnames | `server1,server2,server3` | -                      |
| `SSH_USER`           | SSH username for server access           | `root`                    | `root`                 |
| `TRAEFIK_SERVER`     | Hostname of server to deploy Traefik to  | `server1`                 | -                      |
| `TRAEFIK_ACME_EMAIL` | Email for Let's Encrypt certificates     | `admin@scottkey.me`       | `admin@${BASE_DOMAIN}` |

## Optional Variables

| Variable                 | Description                                                                | Example               |
| ------------------------ | -------------------------------------------------------------------------- | --------------------- |
| `TAILNET_NAME`           | Tailscale tailnet name (fallback when primary domain DNS isn't configured) | `your-tailnet.ts.net` |
| `SSH_KEY_PATH`           | Path to SSH private key (local only)                                       | `~/.ssh/id_rsa`       |
| `TRAEFIK_DASHBOARD_AUTH` | Basic auth for Traefik dashboard                                           | `admin:$$apr1$$...`   |
| `DEPLOY_ENV`             | Deployment environment (auto-detected)                                     | `local` or `ci`       |

## AdGuard Home Configuration (Local Network DNS)

To automatically configure DNS records on your local network (when Tailscale is OFF), set these variables:

| Variable           | Description                                            | Example                   |
| ------------------ | ------------------------------------------------------ | ------------------------- |
| `ADGUARD_HOST`     | AdGuard Home URL (usually your router IP on port 3000) | `http://192.168.1.1:3000` |
| `ADGUARD_USERNAME` | AdGuard Home admin username (set during initial setup) | `admin`                   |
| `ADGUARD_PASSWORD` | AdGuard Home admin password (set during initial setup) | `your-password`           |

**How to get AdGuard Home credentials:**

1. **Find AdGuard Home URL:**
   - Check your router's admin interface
   - Look for AdGuard Home in your router's services/apps
   - Common URLs: `http://192.168.1.1:3000`, `http://10.0.0.1:3000`, `http://router.local:3000`
   - Or check your router's DHCP settings to see what DNS server is assigned

2. **Get Username/Password:**
   - These were set during AdGuard Home's initial setup
   - If you forgot them, you can reset via AdGuard Home's web interface
   - Access the web interface at the URL above and look for "Settings" → "General settings" → "Change password"

## Server-Specific Variables

For each server in your `SERVERS` list, you can optionally set:

| Variable Pattern        | Description                             | Example                           |
| ----------------------- | --------------------------------------- | --------------------------------- |
| `<SERVER>_TAILSCALE_IP` | Tailscale IP for DNS setup              | `SERVER1_TAILSCALE_IP=100.64.1.1` |
| `<SERVER>_LOCAL_IP`     | Local network IP (for AdGuard Home DNS) | `MAPLE_LOCAL_IP=10.10.10.130`     |

**Note**: Variable names are uppercase with the server hostname in uppercase. For example, if `SERVERS=maple,willow`, you can set:
- `MAPLE_TAILSCALE_IP=100.99.36.15` (Tailscale IP)
- `MAPLE_LOCAL_IP=10.10.10.130` (Local network IP)
- `WILLOW_TAILSCALE_IP=100.xx.xx.xx`
- `WILLOW_LOCAL_IP=10.10.10.131`

## Configuration Examples

### Minimal Configuration

```bash
BASE_DOMAIN=scottkey.me
SERVERS=server1,server2
TRAEFIK_SERVER=server1
TRAEFIK_ACME_EMAIL=admin@scottkey.me
SSH_USER=root
```

### Full Configuration

```bash
BASE_DOMAIN=scottkey.me
SERVERS=server1,server2,server3
TRAEFIK_SERVER=server1
TRAEFIK_ACME_EMAIL=admin@scottkey.me
SSH_USER=root
SSH_KEY_PATH=~/.ssh/id_rsa

# Optional: Tailscale tailnet name (fallback when primary domain DNS isn't configured)
TAILNET_NAME=your-tailnet.ts.net

# Optional: Tailscale IPs for DNS setup
SERVER1_TAILSCALE_IP=100.64.1.1
SERVER2_TAILSCALE_IP=100.64.1.2
SERVER3_TAILSCALE_IP=100.64.1.3

# Optional: Traefik dashboard auth
TRAEFIK_DASHBOARD_AUTH=admin:$$apr1$$hashedpassword
```

### With Tailscale Fallback

If your primary domain DNS isn't configured yet, add `TAILNET_NAME` to use Tailscale machine names as fallback:

```bash
BASE_DOMAIN=scottkey.me
SERVERS=server1,server2
TRAEFIK_SERVER=server1
TRAEFIK_ACME_EMAIL=admin@scottkey.me
SSH_USER=root
TAILNET_NAME=your-tailnet.ts.net
```

This allows the script to connect via `server1.your-tailnet.ts.net` if `server1.scottkey.me` doesn't resolve yet.

## GitHub Actions Configuration

### Variables

Set these in **Settings → Secrets and variables → Actions → Variables**:

- `BASE_DOMAIN`
- `SERVERS` (comma-separated)
- `SSH_USER`
- `TRAEFIK_SERVER`
- `TRAEFIK_ACME_EMAIL`

### Secrets

Set these in **Settings → Secrets and variables → Actions → Secrets**:

- `SSH_PRIVATE_KEY` - SSH private key for server access
- `TS_OAUTH_CLIENT_ID` - Tailscale OAuth client ID
- `TS_OAUTH_SECRET` - Tailscale OAuth secret
- `TS_AUTHKEY` - Tailscale auth key (alternative to OAuth)

## Server Naming

Servers are identified by their hostname (without domain). The full FQDN is constructed as:
```
<hostname>.<BASE_DOMAIN>
```

For example, with `BASE_DOMAIN=scottkey.me` and `SERVERS=server1,server2`:
- `server1` → `server1.scottkey.me`
- `server2` → `server2.scottkey.me`

## Environment Detection

The system automatically detects the deployment environment:

- **Local**: When `DEPLOY_ENV` is not set and not in CI, defaults to `local`
- **CI/CD**: When `CI` or `GITHUB_ACTIONS` is set, defaults to `ci`

You can override by setting `DEPLOY_ENV` explicitly.

## Variable Precedence

1. Explicitly set environment variables
2. Values from `.env` file (local only)
3. GitHub Actions variables/secrets (CI only)
4. Default values

## Best Practices

1. **Never commit `.env`** - It's in `.gitignore` for a reason
2. **Use descriptive server names** - Make hostnames meaningful
3. **Set Tailscale IPs** - Makes DNS setup easier
4. **Use GitHub Variables for non-sensitive config** - Secrets for sensitive data
5. **Document custom configs** - Add comments in `.env` for team members

## Validation

The deployment scripts validate:
- `SERVERS` is not empty
- `TRAEFIK_SERVER` is in the `SERVERS` list
- `BASE_DOMAIN` is set
- Required secrets are available (CI only)

## Troubleshooting

### Variable Not Found

If a variable isn't being picked up:
1. Check spelling (case-sensitive)
2. Ensure `.env` is in project root
3. Restart terminal/shell after editing `.env`
4. Check variable is exported (for sub-processes)

### Server Not Found

If a server isn't being deployed to:
1. Verify server hostname is in `SERVERS` list
2. Check hostname matches exactly (case-sensitive)
3. Ensure server is accessible via SSH

### See Also

- [Quick Start Guide](QUICKSTART.md)
- [GitHub Actions Setup](ACTIONS.md)

