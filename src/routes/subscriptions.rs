use std::sync::Arc;

use axum::{Form, Json, extract::State};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::{NewSubscriber, SubscriberEmail, SubscriberName},
    error::AppError,
    startup::AppState,
};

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
#[tracing::instrument(skip(state, form), fields(
    subscriber_email = %form.email,
    subscriber_name = %form.name
))]
pub async fn subscribe(
    State(state): State<Arc<AppState>>,
    Form(form): Form<SubscriptionData>,
) -> Result<Json<SubscribeReponse>, AppError> {
    println!("Received subscription: {} <{}>", form.name, form.email);

    let new_subscriber = match form.try_into() {
        Ok(s) => s,
        Err(e) => return Err(AppError::BadRequest(e)),
    };

    insert_subscriber(&state.connection, &new_subscriber).await?;

    Ok(Json(SubscribeReponse {
        status_code: "0".to_string(),
    }))
}

impl TryFrom<SubscriptionData> for NewSubscriber {
    type Error = String;

    fn try_from(value: SubscriptionData) -> Result<Self, Self::Error> {
        let name = SubscriberName::parse(value.name)?;
        let email = SubscriberEmail::parse(value.email)?;
        Ok(Self { name, email })
    }
}

#[tracing::instrument(
    name = "Saving new subscriber details in the database",
    skip(new_subscriber, pool)
)]
pub async fn insert_subscriber(
    pool: &PgPool,
    new_subscriber: &NewSubscriber,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
    INSERT INTO subscriptions (id, email, name, subscribed_at)
    VALUES ($1, $2, $3, $4)
            "#,
        Uuid::new_v4(),
        new_subscriber.email.as_ref(),
        new_subscriber.name.as_ref(),
        Utc::now()
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to execute query: {:?}", e);
        e
    })?;
    Ok(())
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
