use actix_web::{HttpResponse, get, web};
use serde_json::json;

use crate::{error::Error, models::Bank, pool, responses::ApiData};

pub fn config(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/bank").service(get_banks));
}

#[get("/banks")]
async fn get_banks() -> Result<HttpResponse, Error> {
  let banks = Bank::get_all(&*pool()).await?;

  return Ok(HttpResponse::Ok().json(ApiData {
    data: json!({"banks": banks}),
    meta: (),
  }));
}

#[get("/bank/{name}")]
async fn get_bank(path: web::Path<(String,)>) -> Result<HttpResponse, Error> {
  let (bank_name,) = path.into_inner();
  let bank = Bank::get_by_name(&*pool(), bank_name).await?;

  return Ok(HttpResponse::Ok().json(ApiData {
    data: json!({"bank": bank}),
    meta: (),
  }));
}
