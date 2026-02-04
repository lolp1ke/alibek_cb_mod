use actix_web::web;

mod bank;

pub fn root(cfg: &mut web::ServiceConfig) {
  cfg.configure(bank::config);
}
