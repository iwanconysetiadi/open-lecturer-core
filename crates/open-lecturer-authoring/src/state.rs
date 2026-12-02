use std::path::PathBuf;

#[derive(Clone)]
pub struct AuthoringRouterState {
    /// Root directory for per-user compile scratch dirs.
    pub work_dir: PathBuf,
}
