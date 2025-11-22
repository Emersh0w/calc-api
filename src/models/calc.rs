use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams)]
pub struct CalcQuery {
    #[param(example = "10*5+2")]
    pub expr: String,
    pub format: Option<String>,
}

#[derive(ToSchema, Serialize)]
pub struct CalcResult(pub f64);
