# Traefik Configuration

Traefik is deployed to `maple.scottkey.me` and provides SSL/TLS termination for services accessible on both your Tailscale network and local network.

## Overview

Traefik acts as a reverse proxy and load balancer, automatically discovering Docker containers and routing traffic with SSL certificates from Let's Encrypt.

## Configuration Files

- `src/compose-files/traefik-compose.yaml` - Main Traefik Docker Compose configuration
- `traefik.env.example` - Example environment variables file (in project root)

## Setup Instructions

### 1. Create Environment File

On `maple.scottkey.me`, create `/root/traefik.env`:

```bash
# Let's Encrypt email (required)
ACME_EMAIL=admin@scottkey.me

# Traefik Dashboard Basic Auth (optional but recommended)
# Generate with: echo $(htpasswd -nb admin yourpassword) | sed -e s/\\$/\\$\\$/g
TRAEFIK_DASHBOARD_AUTH=admin:$$apr1$$...
```

### 2. Generate Dashboard Password (Optional)

To secure the Traefik dashboard:

```bash
# Install htpasswd if needed
apt-get install apache2-utils  # Debian/Ubuntu
# or
yum install httpd-tools        # CentOS/RHEL

# Generate password hash
htpasswd -nb admin yourpassword | sed -e s/\\$/\\$\\$/g
```

Copy the output to `TRAEFIK_DASHBOARD_AUTH` in your `traefik.env` file.

### 3. DNS Configuration

For services to work on both Tailscale and local network:

#### Tailscale Network
- Services are automatically accessible via Tailscale MagicDNS
- Domains like `portainer.scottkey.me` work automatically

#### Local Network
You need to configure local DNS to resolve the same hostnames:

**Option A: Router DNS (Recommended)**
- Configure your router's DNS to resolve `*.scottkey.me` to `maple.scottkey.me`'s local IP
- Or use a local DNS server (Pi-hole, AdGuard Home, etc.)

**Option B: Hosts File (Per Device)**
Add to `/etc/hosts` (Linux/Mac) or `C:\Windows\System32\drivers\etc\hosts` (Windows):
```
192.168.x.x  portainer.scottkey.me
192.168.x.x  traefik.scottkey.me
```

Replace `192.168.x.x` with maple's local IP address.

### 4. Port Requirements

Ensure these ports are open on `maple.scottkey.me`:
- **80** - HTTP (for Let's Encrypt challenges)
- **443** - HTTPS (for SSL/TLS traffic)
- **8080** - Traefik Dashboard (optional, can be removed)

### 5. Deployment

Traefik is automatically deployed via GitHub Actions after Portainer agents are installed. The workflow:
1. Deploys Portainer agents to both servers
2. Deploys Traefik to maple.scottkey.me

## Service Configuration

To expose a service through Traefik, add these labels to your Docker Compose service:

```yaml
services:
  myservice:
    image: myimage:latest
    networks:
      - traefik_network
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.myservice.rule=Host(`myservice.scottkey.me`)"
      - "traefik.http.routers.myservice.entrypoints=websecure"
      - "traefik.http.routers.myservice.tls.certresolver=letsencrypt"
      - "traefik.http.services.myservice.loadbalancer.server.port=8080"
      # Optional: Redirect HTTP to HTTPS
      - "traefik.http.routers.myservice-http.rule=Host(`myservice.scottkey.me`)"
      - "traefik.http.routers.myservice-http.entrypoints=web"
      - "traefik.http.routers.myservice-http.middlewares=redirect-to-https"
      - "traefik.http.middlewares.redirect-to-https.redirectscheme.scheme=https"
      - "traefik.http.middlewares.redirect-to-https.redirectscheme.permanent=true"

networks:
  traefik_network:
    name: traefik_network
    external: true
```

## Accessing Services

Once configured, services are accessible at:
- **Tailscale**: `https://service.scottkey.me` (via Tailscale network)
- **Local Network**: `https://service.scottkey.me` (via local network, if DNS configured)

## Traefik Dashboard

Access the Traefik dashboard at:
- `http://maple.scottkey.me:8080` (direct access)
- `https://traefik.scottkey.me` (via Traefik, if configured with auth)

## Troubleshooting

### Certificates Not Issuing

1. Ensure port 80 is accessible (required for Let's Encrypt HTTP challenge)
2. Check Traefik logs: `docker logs traefik`
3. Verify DNS resolution works for your domain
4. Check Let's Encrypt rate limits (5 certs per week per domain)

### Services Not Accessible

1. Verify the service is on the `traefik_network`:
   ```bash
   docker network inspect traefik_network
   ```

2. Check Traefik has discovered the service:
   - Visit Traefik dashboard
   - Check HTTP routers and services

3. Verify labels are correct in the service's Docker Compose file

### Network Issues

If services on different servers can't communicate:
1. Ensure `traefik_network` exists on all servers:
   ```bash
   docker network create traefik_network
   ```
2. For cross-server communication, consider using Docker Swarm or overlay networks

## Security Recommendations

1. **Secure Dashboard**: Enable basic auth for the Traefik dashboard
2. **Remove Insecure API**: Set `--api.insecure=false` and use proper authentication
3. **Firewall Rules**: Only expose necessary ports (80, 443)
4. **Regular Updates**: Keep Traefik updated to the latest version

## Let's Encrypt Certificates

Certificates are stored in the `traefik_letsencrypt` volume and automatically renewed. To view certificates:

```bash
docker exec traefik ls -la /letsencrypt/acme.json
```

**Note**: The `acme.json` file contains private keys. Keep it secure and backed up.

