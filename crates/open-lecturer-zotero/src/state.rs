use std::sync::Arc;

use crate::service::ZoteroService;

#[derive(Clone)]
pub struct ZoteroRouterState {
    pub service: Arc<ZoteroService>,
}
