# Tailscale DNS Configuration for Custom Domains

To use custom domains with Tailscale for your servers, you have several options:

## Option 1: Tailscale DNS Records (Recommended)

Tailscale supports custom DNS records. You can add them in the Tailscale Admin Console:

1. Go to [Tailscale Admin Console](https://login.tailscale.com/admin/dns)
2. Navigate to **DNS** → **Nameservers**
3. Add custom DNS records for each server:
   - `<server1>.<your-domain>` → Tailscale IP of server1
   - `<server2>.<your-domain>` → Tailscale IP of server2
   - (repeat for all servers)

**To find Tailscale IPs:**
- On each server, run: `tailscale ip -4`
- Or check in the Tailscale Admin Console under **Machines**

## Option 2: Local /etc/hosts File (Quick Test)

For immediate testing, add entries to `/etc/hosts`:

```bash
# Get Tailscale IPs first
# On each server: tailscale ip -4

# Then add to /etc/hosts (requires sudo)
sudo nano /etc/hosts

# Add lines like (replace with your servers):
100.x.x.x  server1.scottkey.me
100.x.x.x  server2.scottkey.me
100.x.x.x  server3.scottkey.me
```

**Tip:** Use `./bin/deploy setup-dns` to automate this process.

## Option 3: Configure MagicDNS with Custom Domain

1. Go to [Tailscale Admin Console](https://login.tailscale.com/admin/dns)
2. Enable **MagicDNS**
3. Add `scottkey.me` to **Search Domains**
4. Configure **Split DNS** to route `scottkey.me` queries to your internal DNS

## Option 4: Use Tailscale Machine Names

If DNS setup is complex, you can temporarily use Tailscale machine names:
- `<server1>.your-tailnet-name.ts.net`
- `<server2>.your-tailnet-name.ts.net`

Then update your `SERVERS` variable to use these names, or configure DNS records in Tailscale.

## Finding Your Tailscale IPs

Run this on each server to get their Tailscale IP:

```bash
tailscale ip -4
```

Or check the Admin Console under **Machines** to see all IPs.

## Testing DNS Resolution

After configuration, test with:

```bash
# Test all servers
./bin/deploy test

# Or test manually for each server:
# macOS/Linux
ping <server>.<your-domain>
nslookup <server>.<your-domain>

# Check if it resolves to Tailscale IP (starts with 100.x.x.x)
getent hosts <server>.<your-domain>
```

## Quick Setup Script

Use the Rust CLI to set up DNS:

```bash
./bin/deploy setup-dns
```

This will prompt you for Tailscale IPs and automatically configure `/etc/hosts`.

