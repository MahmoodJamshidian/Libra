use crate::conf::Config;

#[derive(Clone)]
#[allow(unused)]
pub struct AppState {
    conf: Config,
}

#[allow(unused)]
impl AppState {
    pub fn init() -> Self {
        let conf: Config = Config::from_dotenv().expect("cannot load dotenv file");

        Self {
            conf: conf,
        }
    }
}