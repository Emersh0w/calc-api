use utoipa::OpenApi;

use crate::models::calc::CalcResult;

#[derive(OpenApi)]
#[openapi(
    paths(crate::routes::calculate::calculate),
    components(
        schemas(CalcResult)
    ),
    tags(
        (name = "Calculadora", description = "API de cálculo matemático extremamente rápida em Rust.")
    ),
    info(
        title = "Rust Calculator API",
        version = "1.0.0",
        description = "Uma API de cálculo matemático simples e de alta performance."
    )
)]
pub struct ApiDoc;
