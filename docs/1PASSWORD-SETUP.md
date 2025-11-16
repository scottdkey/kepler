# 1Password Integration Setup

This guide explains how to set up 1Password integration for automatically loading environment variables when working in this project.

## Overview

The homelab project supports loading environment variables from 1Password, making it easy to manage secrets without committing them to git. When you enter the project directory, environment variables are automatically loaded from a 1Password item.

## Prerequisites

1. **1Password CLI** - Install from https://1password.com/downloads/command-line/
2. **direnv** (optional but recommended) - Install with `brew install direnv`
3. **jq** (required for direnv) - Install with `brew install jq`

## Quick Setup

### 1. Install 1Password CLI

```bash
# macOS
brew install --cask 1password-cli

# Or download from: https://1password.com/downloads/command-line/
```

### 2. Sign in to 1Password CLI

```bash
op signin
```

Follow the prompts to authenticate with your 1Password account.

### 3. Create 1Password Item with Environment Variables

You can manually create a 1Password item with all environment variables from `env.example`:

1. Create a new Secure Note in 1Password
2. Name it `homelab-env` (or set `OP_ITEM` environment variable to use a different name)
3. Add fields for each environment variable from `env.example`
4. Set field types: use "Concealed" for passwords/secrets/tokens, "Text" for others

### 4. Fill in the Values

1. Open 1Password
2. Find the item `homelab-env` (or whatever name you used)
3. Fill in the values for each field
4. Save the item

### 5. Set up Automatic Loading

#### Option A: Using direnv (Recommended)

direnv automatically loads environment variables when you enter the directory.

1. **Install direnv:**
   ```bash
   brew install direnv
   ```

2. **Add to your shell config:**
   
   For zsh (`~/.zshrc`):
   ```bash
   eval "$(direnv hook zsh)"
   ```
   
   For bash (`~/.bashrc` or `~/.bash_profile`):
   ```bash
   eval "$(direnv hook bash)"
   ```

3. **Reload your shell:**
   ```bash
   source ~/.zshrc  # or source ~/.bashrc
   ```

4. **Allow the directory:**
   ```bash
   cd /path/to/homelab
   direnv allow
   ```

Now, whenever you `cd` into the homelab directory, environment variables will be automatically loaded from 1Password!

#### Option B: Automatic Loading via Kepler CLI

The `kepler` CLI automatically loads environment variables from 1Password when you run any command. No manual loading is needed - just run `kepler` commands and it will automatically:

1. Check if 1Password CLI is available
2. Auto-sign in if `OP_ACCOUNT` is set or if only one account exists
3. Load environment variables from the 1Password item (default: `automatons/homelab-env` or `homelab-env`)
4. Use loaded variables (existing environment variables take precedence)

## Usage

### Using a Different 1Password Item

If you want to use a different 1Password item name or vault:

```bash
export OP_ITEM=Private/homelab-secrets
```

Then run the load script or let direnv reload.

### Viewing Loaded Variables

To see what variables are loaded:

```bash
# With direnv, variables are automatically loaded
env | grep -E '^(BASE_DOMAIN|SERVERS|SSH_|TRAEFIK_|ADGUARD_|MAPLE_|WILLOW_)'

# Or run any kepler command - it will show what variables were loaded from 1Password
kepler test
```

### Variable Precedence

Environment variables are loaded in this order (later takes precedence):

1. System environment variables
2. `.env` file (if exists)
3. 1Password secrets (via `.envrc` or automatically by `kepler` CLI)

This means:
- Variables already set in your shell won't be overwritten
- `.env` file values override 1Password values
- System environment variables take highest precedence

## Troubleshooting

### "1Password CLI not found"

Install the 1Password CLI:
```bash
brew install --cask 1password-cli
```

### "1Password CLI not signed in"

Sign in to 1Password:
```bash
op signin
```

### "Could not load 1Password item"

1. Check that the item exists:
   ```bash
   op item get homelab-env
   ```

2. If using a different vault/item:
   ```bash
   export OP_ITEM=Private/homelab-secrets
   ```

3. Make sure you have access to the item in 1Password

### "direnv: error .envrc is blocked"

Run:
```bash
direnv allow
```

### Variables not loading

1. Check that direnv is working:
   ```bash
   direnv status
   ```

2. Check that the hook is in your shell config:
   ```bash
   grep direnv ~/.zshrc  # or ~/.bashrc
   ```

3. The `kepler` CLI automatically loads from 1Password - just run any command:
   ```bash
   kepler test
   ```

### "jq: command not found"

Install jq:
```bash
brew install jq
```

## Security Notes

1. **Never commit `.env` files** - They're in `.gitignore` for a reason
2. **1Password items are encrypted** - Your secrets are safe in 1Password
3. **Environment variables are in memory** - They're not written to disk
4. **Use 1Password CLI authentication** - Requires your 1Password account to be signed in

## See Also

- [Configuration Reference](CONFIGURATION.md) - All environment variables
- [Quick Start Guide](QUICKSTART.md) - Getting started with the project
- [1Password CLI Documentation](https://support.1password.com/command-line/)

