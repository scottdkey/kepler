pub mod adguard;
pub mod caddy;
pub mod cloudflare;
pub mod codegen;
pub mod network;
pub mod portainer;
pub mod provision_vm;
pub mod tailscale;
pub mod traefik;
pub mod unraid;

pub use adguard::AdGuardService;
pub use caddy::CaddyService;
pub use cloudflare::CloudflareService;
pub use codegen::CodegenService;
pub use portainer::PortainerService;
pub use tailscale::TailscaleService;
