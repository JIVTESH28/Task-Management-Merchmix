//! Swagger description of the API.

use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

/// Base OpenAPI document. Routes add themselves as they are registered.
#[derive(OpenApi)]
#[openapi(
    info(title = "Task App API", description = "Tasks with two-step login and role checks."),
    modifiers(&BearerAuth)
)]
pub struct ApiDoc;

/// Adds the bearer token scheme to the document.
struct BearerAuth;

impl Modify for BearerAuth {
    /// Registers the `bearer` security scheme.
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let scheme = HttpBuilder::new()
            .scheme(HttpAuthScheme::Bearer)
            .bearer_format("JWT")
            .build();
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme("bearer", SecurityScheme::Http(scheme));
    }
}
