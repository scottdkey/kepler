#!/bin/bash

# Script to run connectivity tests directly in the Caddy container
# This script will SSH to the server and execute tests in the container

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

echo -e "${CYAN}=========================================="
echo "  Caddy Container Connectivity Tests"
echo "==========================================${NC}"
echo ""

# Check if kepler CLI is available
if ! command -v kepler &> /dev/null; then
    echo -e "${RED}Error: kepler CLI not found${NC}"
    echo "Please build and install kepler CLI first"
    exit 1
fi

# Get config to find server details
# We'll use the kepler CLI's internal mechanisms
echo -e "${YELLOW}Connecting to Caddy server...${NC}"

# Run tests using kepler's test connectivity function
# But first, let's try to get the server info and run commands directly

# For now, let's create a simple test that can be run via SSH
# The user will need to provide server details or we use defaults

SERVER="${CADDY_SERVER:-willow}"
SSH_USER="${SSH_USER:-root}"

echo -e "${CYAN}Testing connectivity from Caddy container on ${SERVER}...${NC}"
echo ""

# Test commands to run in the container
cat << 'EOF' | ssh -o StrictHostKeyChecking=no -o ConnectTimeout=10 ${SSH_USER}@${SERVER} bash
echo "=== Testing from Caddy Container ==="
echo ""

# Check if container exists
if ! docker ps | grep -q caddy; then
    echo "⚠ Error: Caddy container not found"
    exit 1
fi

echo "Container status:"
docker ps --filter name=caddy --format "{{.Names}}\t{{.Status}}"
echo ""

# Test willow (10.10.10.10:80)
echo "Testing willow.scottkey.me → http://10.10.10.10:80"
echo -n "  TCP: "
docker exec caddy sh -c "timeout 3 nc -zv 10.10.10.10 80 2>&1" | grep -q "succeeded\|open" && echo "✓ Reachable" || echo "✗ Unreachable"
echo -n "  HTTP: "
docker exec caddy sh -c "timeout 5 wget --spider --no-check-certificate -q -O /dev/null http://10.10.10.10:80 2>&1 && echo 'OK' || echo 'FAILED'" | grep -q "OK" && echo "✓ Responding" || echo "✗ Not responding"
echo ""

# Test portainer (10.10.10.10:9000)
echo "Testing portainer.scottkey.me → http://10.10.10.10:9000"
echo -n "  TCP: "
docker exec caddy sh -c "timeout 3 nc -zv 10.10.10.10 9000 2>&1" | grep -q "succeeded\|open" && echo "✓ Reachable" || echo "✗ Unreachable"
echo -n "  HTTP: "
docker exec caddy sh -c "timeout 5 wget --spider --no-check-certificate -q -O /dev/null http://10.10.10.10:9000 2>&1 && echo 'OK' || echo 'FAILED'" | grep -q "OK" && echo "✓ Responding" || echo "✗ Not responding"
echo ""

# Test unify (10.10.10.10:8443)
echo "Testing unify.scottkey.me → https://10.10.10.10:8443"
echo -n "  TCP: "
docker exec caddy sh -c "timeout 3 nc -zv 10.10.10.10 8443 2>&1" | grep -q "succeeded\|open" && echo "✓ Reachable" || echo "✗ Unreachable"
echo -n "  HTTPS: "
docker exec caddy sh -c "timeout 5 wget --spider --no-check-certificate -q -O /dev/null https://10.10.10.10:8443 2>&1 && echo 'OK' || echo 'FAILED'" | grep -q "OK" && echo "✓ Responding" || echo "✗ Not responding"
echo ""

# Test maple (10.10.10.130:80)
echo "Testing maple.scottkey.me → http://10.10.10.130:80"
echo -n "  TCP: "
docker exec caddy sh -c "timeout 3 nc -zv 10.10.10.130 80 2>&1" | grep -q "succeeded\|open" && echo "✓ Reachable" || echo "✗ Unreachable"
echo -n "  HTTP: "
docker exec caddy sh -c "timeout 5 wget --spider --no-check-certificate -q -O /dev/null http://10.10.10.130:80 2>&1 && echo 'OK' || echo 'FAILED'" | grep -q "OK" && echo "✓ Responding" || echo "✗ Not responding"
echo ""

# Test opn (10.10.10.1:443)
echo "Testing opn.scottkey.me → https://10.10.10.1:443"
echo -n "  TCP: "
docker exec caddy sh -c "timeout 3 nc -zv 10.10.10.1 443 2>&1" | grep -q "succeeded\|open" && echo "✓ Reachable" || echo "✗ Unreachable"
echo -n "  HTTP: "
docker exec caddy sh -c "timeout 5 wget --spider --no-check-certificate -q -O /dev/null https://10.10.10.1:443 2>&1 && echo 'OK' || echo 'FAILED'" | grep -q "OK" && echo "✓ Responding" || echo "✗ Not responding"
echo ""

echo "=== Caddy Logs (Recent Errors) ==="
docker logs caddy --tail 30 2>&1 | grep -E "(timeout|refused|502|dial tcp|i/o timeout|error)" | tail -10 || echo "No recent errors found"
echo ""

echo "=== Network Configuration ==="
echo "Routes to 10.10.10.10:"
ip route | grep "10.10.10.10" || echo "  No specific route found"
echo ""
echo "iptables NAT rules:"
iptables -t nat -L -n 2>/dev/null | grep -E "(10.10.10.10|10.10.10.214)" || echo "  No matching NAT rules found"
EOF

echo ""
echo -e "${GREEN}Tests completed${NC}"

