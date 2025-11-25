// Utility modules for common functionality
pub mod binaries;
pub mod cleanup;
pub mod codegen;
pub mod deployment;
pub mod docker;
pub mod install;
pub mod logger;
pub mod onepassword;
pub mod process;
pub mod ssh;
pub mod subprocess;

pub use binaries::{APP_BINARY_NAME, CLI_BINARY_NAME};
pub use cleanup::cleanup_services;
pub use codegen::CodegenService;
pub use deployment::{prepare_multi_server_deployment, prepare_server_deployment};
pub use docker::DockerComposeCommand;
pub use install::{
    build_and_install, build_and_install_with_profile, build_kepler, build_kepler_with_profile,
    install, uninstall,
};
pub use logger::{
    debug_msg, error_msg, info_msg, init as init_logger, print, print_colored, print_error,
    print_info, print_success, print_warning, progress_msg, start_loading, success_msg, warn_msg,
    LoadingSpinner,
};
pub use onepassword::{
    cleanup_unused_vars, generate_env_example_from_1password, update_from_env_example,
};
pub use process::{
    get_default_timeout, spawn_and_wait_with_timeout, wait_for_process_with_timeout,
};
pub use ssh::{cleanup_ssh, setup_ssh, setup_ssh_for_server, test_ssh_connection, SshClient};
pub use subprocess::{
    get_active_subprocess_count, get_active_subprocess_pids, get_max_concurrent_subprocesses,
    kill_subprocess, spawn_command_subprocess, spawn_command_subprocess_detached,
};
