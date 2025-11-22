use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use meval::eval_str;

use crate::models::calc::{CalcQuery, CalcResult};

#[utoipa::path(
    get,
    path = "/calc",
    params(CalcQuery),
    responses(
        (status = 200, description = "Success", content(
            ("application/json" = CalcResult),
            ("text/plain" = String)
        )),
        (status = 400, description = "Bad request")
    ),
    tag = "Calculator"
)]

pub async fn calculate(Query(query): Query<CalcQuery>) -> Response {
    let result = match eval_str(&query.expr) {
        Ok(v) => v,
        Err(e) => {
            let msg = format!("Erro ao processar expressão: {}", e);
            return (StatusCode::BAD_REQUEST, msg).into_response();
        }
    };

    let format = query.format.unwrap_or_else(|| "json".into());

    match format.as_str() {
        "text" => (
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "text/plain")],
            result.to_string(),
        )
            .into_response(),

        "json" => (StatusCode::OK, Json(CalcResult(result))).into_response(),

        _ => (
            StatusCode::BAD_REQUEST,
            "Invalid format. Use 'json' or 'text'.",
        )
            .into_response(),
    }
}
