//! Finding a program by its bare name, as a shell would, but never in the current folder. It only finds: starting the program is
//! the caller's business. (Starting a program from typed text stays in `runcmd`, which only the address field's Enter handler
//! reaches; see `address_cmd`'s tests.)

use std::path::PathBuf;

/// The first `name.<ext>` (extensions tried in the order given) in System32, the Windows folder, the PATH and WindowsApps
/// (`runcmd::search_dirs`): never the current folder, so a `code.cmd` planted in a downloaded repository is not what a bare
/// `code` starts.
pub fn find_on_path(name: &str, exts: &[&str]) -> Option<PathBuf> {
    crate::runcmd::search_dirs()
        .into_iter()
        .find_map(|d| exts.iter().map(|e| d.join(format!("{name}.{e}"))).find(|p| crate::runcmd::is_program_file(p)))
}
