// Command handlers module
pub mod backup;
pub mod build;
pub mod cleanup;
pub mod deploy;
pub mod r#gen;
pub mod install;
pub mod remove;
pub mod service_actions;
pub mod setup;
pub mod test;

pub use backup::{handle_backup, handle_restore};
pub use build::handle_build;
pub use cleanup::handle_cleanup;
pub use deploy::handle_deploy;
pub use install::handle_install;
pub use r#gen::handle_gen;
pub use remove::handle_remove;
pub use setup::handle_setup;
pub use test::handle_test;
