# AdGuard Home Configuration Guide

This guide explains how to get your AdGuard Home credentials for automatic DNS configuration.

## What is AdGuard Home?

AdGuard Home is a network-wide DNS filter that runs on your router. It's used to configure DNS records on your local network so that domain names like `maple.scottkey.me` resolve correctly even when Tailscale is OFF.

## Required Environment Variables

Add these to your `.env` file:

```bash
# AdGuard Home URL (usually your router IP on port 3000)
ADGUARD_HOST=http://192.168.1.1:3000

# AdGuard Home admin username
ADGUARD_USERNAME=admin

# AdGuard Home admin password
ADGUARD_PASSWORD=your-password-here

# Local network IPs (not Tailscale IPs)
MAPLE_LOCAL_IP=10.10.10.130
WILLOW_LOCAL_IP=10.10.10.131
```

## How to Get AdGuard Home Credentials

### Step 1: Find Your AdGuard Home URL

The AdGuard Home URL is typically your router's IP address on port 3000. Here are several ways to find it:

1. **Check your router's admin interface:**
   - Log into your router (usually `http://192.168.1.1` or `http://10.0.0.1`)
   - Look for "AdGuard Home" in the services/apps section
   - Note the IP address and port

2. **Check your router's DHCP settings:**
   - In your router admin, go to DHCP settings
   - Look for the DNS server address
   - This is often the AdGuard Home IP

3. **Common AdGuard Home URLs:**
   - `http://192.168.1.1:3000`
   - `http://10.0.0.1:3000`
   - `http://10.10.10.1:3000`
   - `http://router.local:3000`

4. **Check your network settings:**
   ```bash
   # On macOS/Linux, check what DNS server you're using
   scutil --dns | grep "nameserver\[0\]"
   # or
   cat /etc/resolv.conf
   ```

5. **Try accessing AdGuard Home directly:**
   - Open a browser and try: `http://192.168.1.1:3000` (replace with your router IP)
   - If you see the AdGuard Home login page, that's your URL!

### Step 2: Get Your Username and Password

The username and password were set during AdGuard Home's initial setup.

1. **If you remember them:**
   - Use the username and password you set during setup
   - Common default username: `admin`

2. **If you forgot them:**
   - Access AdGuard Home web interface at the URL from Step 1
   - Look for "Settings" → "General settings" → "Change password"
   - You may need to reset the password if you can't log in
   - Some routers allow resetting AdGuard Home via the router's admin interface

3. **If AdGuard Home is integrated into your router:**
   - Check your router's documentation
   - The credentials might be the same as your router admin credentials
   - Or they might be in a separate "AdGuard Home" section in your router settings

### Step 3: Get Your Local Network IPs

You need the **local network IPs** (not Tailscale IPs) for your servers:

1. **For each server (maple, willow, etc.):**
   - These are the IPs on your local network (e.g., `10.10.10.130`)
   - **NOT** the Tailscale IPs (which start with `100.`)

2. **Find local IPs:**
   ```bash
   # On the server itself
   ip addr show | grep "inet " | grep -v 127.0.0.1
   
   # Or check your router's DHCP client list
   # Log into router → DHCP → Client List
   ```

3. **Example:**
   - `MAPLE_LOCAL_IP=10.10.10.130` (local network)
   - `MAPLE_TAILSCALE_IP=100.99.36.15` (Tailscale - different variable)

## Testing Your Configuration

After setting up your `.env` file, test the connection:

```bash
# Build and run kepler
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features

# Test DNS setup (this will try to connect to AdGuard Home)
./target/release/kepler deploy traefik
```

If the AdGuard Home API connection fails, you'll see an error message with details about what went wrong.

## Troubleshooting

### "Failed to connect to AdGuard Home API"

- **Check the URL:** Make sure `ADGUARD_HOST` is correct and includes `http://` or `https://`
- **Check the port:** AdGuard Home usually runs on port 3000, but your router might use a different port
- **Check network access:** Make sure you can access the AdGuard Home web interface from your browser

### "AdGuard Home authentication failed"

- **Check username/password:** Make sure they're correct (case-sensitive)
- **Try logging in via web interface:** If you can't log in via browser, the credentials are wrong
- **Reset password:** Use AdGuard Home's web interface to reset if needed

### "No local IPs found"

- **Set `_LOCAL_IP` variables:** Make sure you've set `MAPLE_LOCAL_IP`, `WILLOW_LOCAL_IP`, etc.
- **Use local IPs, not Tailscale IPs:** Local IPs are usually `10.x.x.x` or `192.168.x.x`, not `100.x.x.x`

## Example `.env` Configuration

```bash
# Basic config
BASE_DOMAIN=scottkey.me
SERVERS=maple,willow
TRAEFIK_SERVER=maple

# AdGuard Home (local network DNS)
ADGUARD_HOST=http://192.168.1.1:3000
ADGUARD_USERNAME=admin
ADGUARD_PASSWORD=my-secure-password

# Local network IPs
MAPLE_LOCAL_IP=10.10.10.130
WILLOW_LOCAL_IP=10.10.10.131

# Tailscale IPs (optional, for reference)
MAPLE_TAILSCALE_IP=100.99.36.15
WILLOW_TAILSCALE_IP=100.xx.xx.xx
```

## See Also

- [Configuration Reference](CONFIGURATION.md) - Complete environment variable reference
- [Quick Start Guide](QUICKSTART.md) - Get started in 5 minutes

