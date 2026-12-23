use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, State},
    http::{
        HeaderMap, StatusCode,
        header::{ACCEPT, CONTENT_TYPE},
    },
    response::Response,
    routing::get,
};
use serde::{Serialize, de::DeserializeOwned};

use crate::core::{ModuleDescriptor, RegistryError, RegistryService, ResourceDescriptor};

const JSON_MEDIA_TYPE: &str = "application/json";
const MESSAGEPACK_MEDIA_TYPE: &str = "application/msgpack";

#[derive(Clone)]
struct AppState {
    registry: Arc<RegistryService>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

pub fn router(registry: RegistryService) -> Router {
    let state = AppState {
        registry: Arc::new(registry),
    };

    Router::new()
        .route("/health", get(health))
        .route("/modules", get(list_modules).post(register_module))
        .route("/modules/{id}", get(get_module).delete(remove_module))
        .route("/resources", get(list_resources).post(register_resource))
        .route("/resources/{id}", get(get_resource).delete(remove_resource))
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "manafield-core",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn list_modules(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let snapshot = state.registry.snapshot();
    encode_response(&headers, snapshot.modules(), StatusCode::OK)
}

async fn get_module(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let snapshot = state.registry.snapshot();
    let module = snapshot.get_module(&id).ok_or(StatusCode::NOT_FOUND)?;

    encode_response(&headers, module, StatusCode::OK)
}

async fn register_module(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, StatusCode> {
    let module: ModuleDescriptor = decode_request(&headers, &body)?;

    state
        .registry
        .register_module(module.clone())
        .await
        .map_err(registry_error_status)?;

    tracing::info!(event = "audit.module.registered", module_id = %module.id, "Module registered");
    encode_response(&headers, &module, StatusCode::CREATED)
}

async fn remove_module(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let removed = state
        .registry
        .remove_module(&id)
        .await
        .map_err(registry_error_status)?;

    tracing::info!(event = "audit.module.removed", module_id = %id, "Module removed");
    encode_response(&headers, &removed, StatusCode::OK)
}

async fn list_resources(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let snapshot = state.registry.snapshot();
    encode_response(&headers, snapshot.resources(), StatusCode::OK)
}

async fn get_resource(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let snapshot = state.registry.snapshot();
    let resource = snapshot.get_resource(&id).ok_or(StatusCode::NOT_FOUND)?;

    encode_response(&headers, resource, StatusCode::OK)
}

async fn register_resource(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, StatusCode> {
    let resource: ResourceDescriptor = decode_request(&headers, &body)?;

    state
        .registry
        .register_resource(resource.clone())
        .await
        .map_err(registry_error_status)?;

    tracing::info!(event = "audit.resource.registered", resource_id = %resource.id, "Resource registered");
    encode_response(&headers, &resource, StatusCode::CREATED)
}

async fn remove_resource(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let removed = state
        .registry
        .remove_resource(&id)
        .await
        .map_err(registry_error_status)?;

    tracing::info!(event = "audit.resource.removed", resource_id = %id, "Resource removed");
    encode_response(&headers, &removed, StatusCode::OK)
}

fn decode_request<T>(headers: &HeaderMap, body: &[u8]) -> Result<T, StatusCode>
where
    T: DeserializeOwned,
{
    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or(JSON_MEDIA_TYPE);

    if content_type.starts_with(MESSAGEPACK_MEDIA_TYPE) {
        rmp_serde::from_slice(body).map_err(|_| StatusCode::BAD_REQUEST)
    } else if content_type.starts_with(JSON_MEDIA_TYPE) {
        serde_json::from_slice(body).map_err(|_| StatusCode::BAD_REQUEST)
    } else {
        Err(StatusCode::UNSUPPORTED_MEDIA_TYPE)
    }
}

fn registry_error_status(error: RegistryError) -> StatusCode {
    match error {
        RegistryError::DuplicateInstance(_) => StatusCode::CONFLICT,
        RegistryError::ModuleNotFound(_) | RegistryError::ResourceNotFound(_) => {
            StatusCode::NOT_FOUND
        }
        RegistryError::InvalidModule(_) | RegistryError::InvalidResource(_) => {
            StatusCode::BAD_REQUEST
        }
    }
}

fn encode_response<T>(
    headers: &HeaderMap,
    value: &T,
    status: StatusCode,
) -> Result<Response, StatusCode>
where
    T: Serialize + ?Sized,
{
    let wants_messagepack = headers
        .get(ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains(MESSAGEPACK_MEDIA_TYPE));

    let (content_type, body) = if wants_messagepack {
        (
            MESSAGEPACK_MEDIA_TYPE,
            rmp_serde::to_vec_named(value).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        )
    } else {
        (
            JSON_MEDIA_TYPE,
            serde_json::to_vec(value).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        )
    };

    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, content_type)
        .body(Body::from(body))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use serde_json::{Value, json};

    fn consumer() -> Value {
        json!({
            "id":"wiki", "name":"Wiki", "version":"0.1.0", "operations":[],
            "requires":{"capabilities":{
                "state":{"id":"database.postgresql","version":"^1.0.0"},
                "account":{"id":"identity.session","version":"^1.0.0","optional":true}
            }}
        })
    }

    #[tokio::test]
    async fn optional_requirements_round_trip_without_a_provider() {
        for codec in [JSON_MEDIA_TYPE, MESSAGEPACK_MEDIA_TYPE] {
            let state = AppState {
                registry: Arc::new(RegistryService::new()),
            };
            let mut headers = HeaderMap::new();
            headers.insert(CONTENT_TYPE, codec.parse().unwrap());
            headers.insert(ACCEPT, codec.parse().unwrap());
            let mut input = consumer();
            input["requires"]["capabilities"]["state"]["optional"] = json!(false);
            let bytes = if codec == JSON_MEDIA_TYPE {
                serde_json::to_vec(&input).unwrap()
            } else {
                rmp_serde::to_vec_named(&input).unwrap()
            };
            let created =
                register_module(State(state.clone()), headers.clone(), Bytes::from(bytes))
                    .await
                    .unwrap();
            assert_eq!(created.status(), StatusCode::CREATED);
            let detail = get_module(State(state.clone()), Path("wiki".into()), headers.clone())
                .await
                .unwrap();
            let list = list_modules(State(state), headers.clone()).await.unwrap();
            for (response, expected) in [
                (created, consumer()),
                (detail, consumer()),
                (list, json!([consumer()])),
            ] {
                let body = to_bytes(response.into_body(), 8192).await.unwrap();
                let actual: Value = decode_request(&headers, &body).unwrap();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn optional_flag_must_be_a_boolean_in_both_codecs() {
        for bad in [json!(null), json!(0), json!(1), json!("true")] {
            let mut input = consumer();
            input["requires"]["capabilities"]["account"]["optional"] = bad;
            assert!(serde_json::from_value::<ModuleDescriptor>(input.clone()).is_err());
            assert!(
                rmp_serde::from_slice::<ModuleDescriptor>(
                    &rmp_serde::to_vec_named(&input).unwrap()
                )
                .is_err()
            );
        }
        let mut legacy = consumer();
        legacy["requires"]["capabilities"]["account"]
            .as_object_mut()
            .unwrap()
            .remove("optional");
        let descriptor: ModuleDescriptor = serde_json::from_value(legacy.clone()).unwrap();
        assert!(!descriptor.requires.capabilities["account"].optional);
        assert_eq!(serde_json::to_value(descriptor).unwrap(), legacy);
    }
}
