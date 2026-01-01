use std::sync::Arc;

use axum::{Form, Json, extract::State};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::AppError, startup::AppState};

#[derive(Deserialize)]
pub struct SubscriptionData {
    name: String,
    email: String,
}

#[derive(Serialize)]
pub struct SubscribeReponse {
    status_code: String,
}

#[axum::debug_handler]
pub async fn subscribe(
    State(state): State<Arc<AppState>>,
    Form(form): Form<SubscriptionData>,
) -> Result<Json<SubscribeReponse>, AppError> {
    println!("Received subscription: {} <{}>", form.name, form.email);
    sqlx::query!(
        r"
        insert into subscriptions (id, email, name, subscribed_at)
        values ($1, $2, $3, $4)
        ",
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(&state.connection)
    .await?;

    Ok(Json(SubscribeReponse {
        status_code: "0".to_string(),
    }))
}

#[derive(Serialize)]
struct SubscriptionsData {
    id: Uuid,
    email: String,
    name: String,
    subscribed_at: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
pub struct Subscriptions {
    subscriptions: Vec<SubscriptionsData>,
}
#[derive(Serialize)]
pub struct SubscriptionsReponse {
    status_code: String,
    data: Subscriptions,
}

#[axum::debug_handler]
pub async fn subscriptions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<SubscriptionsReponse>, AppError> {
    let subscriptions = sqlx::query_as!(
        SubscriptionsData,
        r"
        select * from subscriptions 
        limit 10
        ",
    )
    .fetch_all(&state.connection)
    .await?;

    Ok(Json(SubscriptionsReponse {
        status_code: "0".to_string(),
        data: Subscriptions { subscriptions },
    }))
}
