use application::services::UserService;
use axum::extract::FromRef;
use shared::config::Config;

#[derive(Clone, FromRef)]
pub struct ApiState {
    pub(crate) services: Services,
    pub(crate) config: Config,
}

impl ApiState {
    pub fn new(config: Config, users: UserService) -> Self {
        let services = Services::new(users);
        Self { config, services }
    }
}

#[derive(Clone, FromRef)]
pub(crate) struct Services {
    pub(crate) users: UserService,
}

impl Services {
    pub(crate) fn new(users: UserService) -> Self {
        Self { users }
    }
}
