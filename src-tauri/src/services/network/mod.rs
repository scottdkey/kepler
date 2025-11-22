// Network service for DNS resolution
pub mod resolver;

pub use resolver::{resolve_hostname, try_resolve_dns, ResolvedTarget};
