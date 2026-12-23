mod ansi;
mod e2e;
mod warn;

/// Let `cmd` use the Git repository in its working directory.
///
/// If the tests are run by a Git hook, then variables like `GIT_DIR` would make
/// it change the repository of the hook.
pub(crate) fn clear_git_env(cmd: &mut std::process::Command) {
    for (key, _) in std::env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            cmd.env_remove(key);
        }
    }
}
