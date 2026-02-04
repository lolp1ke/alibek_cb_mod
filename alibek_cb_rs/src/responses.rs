use serde::Serialize;

#[derive(Serialize)]
pub struct ApiData<T, M>
where
  T: Serialize,
  M: Serialize, {
  pub data: T,
  pub meta: M,
}
