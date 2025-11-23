// Command handlers module
pub mod backup;
pub mod build;
pub mod cleanup;
pub mod r#gen;
pub mod install;
pub mod kill;
pub mod remove;
pub mod service_actions;
pub mod setup;
pub mod stop;
pub mod test;
pub mod update;
pub mod watch;

pub use backup::{handle_backup, handle_restore};
pub use build::handle_build;
pub use cleanup::handle_cleanup;
pub use install::handle_install;
pub use kill::handle_kill;
pub use r#gen::handle_gen;
pub use remove::handle_remove;
pub use setup::handle_setup;
pub use stop::handle_stop;
pub use test::handle_test;
pub use update::handle_update;
pub use watch::handle_watch;
