# DNS Setup for Dual Network Access (Local + Tailscale)

This guide explains how to configure DNS so that the same domain names work on both your local network and Tailscale network.

## Goal

All services should be accessible via the same domain names:
- **On Tailscale**: `https://portainer.scottkey.me` → resolves to Tailscale IP → Traefik on maple
- **On Local Network**: `https://portainer.scottkey.me` → resolves to local IP → Traefik on maple

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Traefik (maple)                      │
│  - Listens on ports 80/443 (both networks)              │
│  - Provides SSL via Let's Encrypt                      │
│  - Routes to services via Docker labels                │
└─────────────────────────────────────────────────────────┘
           ↑                          ↑
           │                          │
    ┌──────┴──────┐          ┌───────┴───────┐
    │ Tailscale    │          │ Local Network │
    │ IP: 100.x.x.x│          │ IP: 192.168.x│
    └──────────────┘          └───────────────┘
```

## DNS Configuration

### Option 1: Tailscale MagicDNS + Local Router DNS (Recommended)

**For Tailscale Network:**
1. Go to: https://login.tailscale.com/admin/dns
2. Enable MagicDNS
3. Add DNS records:
   - `maple.scottkey.me` → `100.99.36.15` (Tailscale IP)
   - `willow.scottkey.me` → `100.101.112.96` (Tailscale IP)
   - `portainer.scottkey.me` → `100.99.36.15` (points to maple where Traefik runs)
   - `traefik.scottkey.me` → `100.99.36.15` (points to maple)

**For Local Network:**
1. Configure your router's DNS or use a local DNS server (Pi-hole, AdGuard Home)
2. Add DNS records pointing to maple's local IP (e.g., `192.168.1.x`):
   - `maple.scottkey.me` → `192.168.1.x` (local IP)
   - `willow.scottkey.me` → `192.168.1.y` (local IP)
   - `portainer.scottkey.me` → `192.168.1.x` (points to maple)
   - `traefik.scottkey.me` → `192.168.1.x` (points to maple)

**Result:** Same domain names work on both networks, automatically resolving to the correct IP.

### Option 2: Split DNS (Advanced)

Configure Tailscale Split DNS to route `scottkey.me` queries:
1. Go to: https://login.tailscale.com/admin/dns
2. Enable MagicDNS
3. Add Split DNS rule:
   - Domain: `scottkey.me`
   - DNS Servers: Your local DNS server IP (or use Tailscale DNS)

### Option 3: /etc/hosts (Per-Device, Temporary)

For testing or if you can't configure router DNS:

**On each device:**
```bash
# Get maple's local IP
ping maple.scottkey.me  # or check your router

# Add to /etc/hosts
sudo nano /etc/hosts

# Add:
192.168.1.x  maple.scottkey.me
192.168.1.x  portainer.scottkey.me
192.168.1.x  traefik.scottkey.me
192.168.1.x  willow.scottkey.me
```

**Note:** This only works on the device where you edit /etc/hosts.

## Traefik Configuration

Traefik is already configured to:
- Listen on ports 80 and 443 (accessible from both networks)
- Provide SSL certificates via Let's Encrypt
- Route traffic based on Host headers (domain names)

No changes needed to Traefik - it works on both networks automatically!

## Service Configuration

All services use the same Traefik labels, which work on both networks:

```yaml
labels:
  - "traefik.enable=true"
  - "traefik.http.routers.myservice.rule=Host(`myservice.scottkey.me`)"
  - "traefik.http.routers.myservice.entrypoints=websecure"
  - "traefik.http.routers.myservice.tls.certresolver=letsencrypt"
```

## Testing

1. **On Tailscale network:**
   ```bash
   curl -k https://portainer.scottkey.me
   # Should resolve to Tailscale IP and work
   ```

2. **On Local network:**
   ```bash
   curl -k https://portainer.scottkey.me
   # Should resolve to local IP and work
   ```

3. **Check DNS resolution:**
   ```bash
   # On Tailscale
   host portainer.scottkey.me
   # Should show Tailscale IP (100.x.x.x)

   # On Local network
   host portainer.scottkey.me
   # Should show local IP (192.168.x.x)
   ```

## GitHub Actions

GitHub Actions already has Tailscale configured. It will:
- Connect to Tailscale network
- Resolve domains via Tailscale DNS
- Deploy services using Tailscale IPs

No additional configuration needed for CI/CD.

## Troubleshooting

### DNS resolves but connection fails
- Check firewall rules (ports 80/443 must be open)
- Verify Traefik is running: `docker ps | grep traefik`
- Check Traefik logs: `docker logs traefik`

### DNS doesn't resolve
- Verify DNS records are added correctly
- Check DNS server is responding: `dig @127.0.0.11 portainer.scottkey.me` (Tailscale)
- Flush DNS cache: `sudo dscacheutil -flushcache` (macOS)

### SSL certificate issues
- Ensure port 80 is accessible (for Let's Encrypt HTTP challenge)
- Check Traefik logs for ACME errors
- Verify domain DNS is resolving correctly

