# Traefik Deployment Guide

This guide will help you deploy Traefik to your local network and access your services.

## Prerequisites

1. **Environment Variables**: Ensure your `.env` file is configured with:
   - `TRAEFIK_SERVER` - The server where Traefik will run (e.g., `maple`)
   - `TRAEFIK_IP` - The dedicated IP address for Traefik (e.g., `10.10.10.131`)
   - `TRAEFIK_INTERFACE` - Network interface (default: `eth0`)
   - `TRAEFIK_SUBNET` - Network subnet (default: inferred from TRAEFIK_IP)
   - `TRAEFIK_ACME_EMAIL` - Email for Let's Encrypt certificates
   - `MAPLE_LOCAL_IP` (or `<SERVER>_LOCAL_IP`) - Local IP of the Traefik server
   - `ADGUARD_HOST`, `ADGUARD_USERNAME`, `ADGUARD_PASSWORD` - For DNS configuration

2. **SSH Access**: Ensure SSH key authentication is set up:
   ```bash
   ssh-copy-id root@maple.scottkey.me
   ```

3. **Docker**: Ensure Docker is installed on the target server.

## Deployment Steps

### 1. Verify Configuration

Check that your environment variables are set:
```bash
# Load environment from 1Password (if using direnv)
cd /Users/scottkey/code/homelab

# Or manually check
cat .env | grep TRAEFIK
```

### 2. Deploy Traefik

```bash
./bin/deploy deploy traefik
```

Or with build:
```bash
./bin/deploy deploy traefik --build
```

### 3. What Happens During Deployment

1. **SSH Connection**: Tests and sets up SSH access to the server
2. **Network Creation**: Creates a `macvlan` network for Traefik's dedicated IP
3. **Container Deployment**: Deploys Traefik with:
   - Standard ports 80 (HTTP) and 443 (HTTPS)
   - Dedicated IP address (separate from Unraid)
   - Let's Encrypt SSL certificates
   - Dashboard at `https://traefik.scottkey.me`
4. **DNS Configuration**: Automatically configures AdGuard Home DNS rewrites
5. **Unraid Integration**: If the server is Unraid, configures Traefik to proxy the Unraid web interface

### 4. Verify Deployment

After deployment, verify:

1. **DNS Resolution**:
   ```bash
   host traefik.scottkey.me
   # Should resolve to TRAEFIK_IP (e.g., 10.10.10.131)
   ```

2. **Traefik Dashboard**:
   ```bash
   curl -k https://traefik.scottkey.me
   # Should return the Traefik dashboard
   ```

3. **Container Status**:
   ```bash
   ssh root@maple.scottkey.me "docker ps | grep traefik"
   ```

### 5. Access Services

Once Traefik is deployed, services with Traefik labels will be automatically exposed:

- **Traefik Dashboard**: `https://traefik.scottkey.me`
- **Unraid Web Interface** (if applicable): `https://maple.scottkey.me`
- **Other Services**: Any service with Traefik labels will be automatically routed

## Troubleshooting

### DNS Not Resolving

If `traefik.scottkey.me` doesn't resolve:

1. **Check AdGuard Home**:
   - Verify DNS rewrites are configured
   - Check that `traefik.scottkey.me` → `TRAEFIK_IP` exists
   - Run: `./bin/deploy setup-dns`

2. **Check Network**:
   ```bash
   # Verify Traefik container has the correct IP
   ssh root@maple.scottkey.me "docker inspect traefik | grep IPAddress"
   ```

3. **Flush DNS Cache**:
   ```bash
   # macOS
   sudo dscacheutil -flushcache && sudo killall -HUP mDNSResponder
   
   # Linux
   sudo systemd-resolve --flush-caches
   ```

### Traefik Not Accessible

If you can't access the Traefik dashboard:

1. **Check Container Status**:
   ```bash
   ssh root@maple.scottkey.me "docker ps -a | grep traefik"
   ```

2. **Check Logs**:
   ```bash
   ssh root@maple.scottkey.me "docker logs traefik"
   ```

3. **Verify Network**:
   ```bash
   ssh root@maple.scottkey.me "docker network inspect traefik_network"
   ```

4. **Check Firewall**:
   - Ensure ports 80 and 443 are open
   - Verify the Traefik IP is accessible on your network

### SSH Connection Issues

If SSH connection fails:

1. **Test SSH Manually**:
   ```bash
   ssh -i ~/.ssh/id_rsa root@maple.scottkey.me "echo OK"
   ```

2. **Copy SSH Key**:
   ```bash
   ssh-copy-id -i ~/.ssh/id_rsa root@maple.scottkey.me
   ```

3. **Check SSH Key Path**:
   - Verify `SSH_KEY_PATH` in `.env` is correct
   - Ensure the key has correct permissions: `chmod 600 ~/.ssh/id_rsa`

## Next Steps

After Traefik is deployed:

1. **Deploy Other Services**: Deploy Portainer agents, Kepler, etc.
2. **Configure Services**: Add Traefik labels to your Docker containers
3. **Monitor**: Check Traefik dashboard for service status
4. **SSL Certificates**: Let's Encrypt certificates will be automatically generated

## Service Labels

To expose a service through Traefik, add these labels to your Docker container:

```yaml
labels:
  - "traefik.enable=true"
  - "traefik.http.routers.myapp.rule=Host(`myapp.scottkey.me`)"
  - "traefik.http.routers.myapp.entrypoints=websecure"
  - "traefik.http.routers.myapp.tls.certresolver=letsencrypt"
```

See the Traefik documentation for more label options.

