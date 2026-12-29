use crate::{Result, catalog};
use axum::{
    Json, Router,
    http::{HeaderValue, header},
    response::Html,
    routing::get,
};
use resh_core::Shell;
use resh_web::{BearerAuth, Config, TerminalService};
use serde::Serialize;
use std::{path::PathBuf, sync::Arc};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

const CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; font-src 'self'; img-src 'self' data:; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";

#[derive(Serialize)]
pub struct Catalog {
    lessons: Vec<catalog::Entry>,
    runtime: &'static str,
    c_runtime: &'static str,
    c_notes: &'static str,
    abi_notes: &'static str,
    foundations: &'static str,
    host_os: &'static str,
    host_arch: &'static str,
    native_linux_abi: bool,
    terminal_enabled: bool,
    static_site: bool,
}

pub fn snapshot(terminal_enabled: bool, static_site: bool) -> Catalog {
    Catalog {
        lessons: catalog::entries(),
        runtime: catalog::RUNTIME,
        c_runtime: crate::syscalls::C_RUNTIME,
        c_notes: crate::syscalls::C_NOTES,
        abi_notes: crate::syscalls::ABI_NOTES,
        foundations: catalog::FOUNDATIONS,
        host_os: if static_site {
            "static website"
        } else {
            std::env::consts::OS
        },
        host_arch: if static_site {
            "not applicable"
        } else {
            std::env::consts::ARCH
        },
        native_linux_abi: !static_site && cfg!(all(target_os = "linux", target_arch = "x86_64")),
        terminal_enabled: terminal_enabled && !static_site,
        static_site,
    }
}

pub fn app(terminal: Option<TerminalService>, assets: PathBuf) -> Router {
    let enabled = terminal.is_some();
    let mut router = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/app.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!("../web/app.css"),
                )
            }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route(
            "/theme.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!("../web/theme.css"),
                )
            }),
        )
        .route(
            "/theme.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript")],
                    include_str!("../web/theme.js"),
                )
            }),
        )
        .route(
            "/InterVariable.woff2",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "font/woff2")],
                    &include_bytes!("../web/InterVariable.woff2")[..],
                )
            }),
        )
        .route(
            "/Inter-LICENSE.txt",
            get(|| async { include_str!("../web/Inter-LICENSE.txt") }),
        )
        .route(
            "/api/catalog",
            get(move || async move { Json(snapshot(enabled, false)) }),
        );
    if let Some(service) = terminal {
        router = router
            .nest("/api/terminal", service.router())
            .nest_service("/assets/resh", ServeDir::new(assets));
    }
    router
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CSP),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
}

pub async fn serve(port: u16, enabled: bool, workspace: PathBuf) -> Result<()> {
    let assets = workspace.join("web/resh");
    let token = if enabled {
        for file in [
            "resh-ui.js",
            "resh-ui.js.LEGAL.txt",
            "resh-ui.css",
            "ghostty-vt.wasm",
            "Ghostty-LICENSE",
        ] {
            if !assets.join(file).is_file() {
                return Err("Resh assets missing. Run: node scripts/build-resh.mjs".into());
            }
        }
        Some(std::env::var("RESH_BEARER_TOKEN")
            .map_err(|_| "terminal opt-in requires RESH_BEARER_TOKEN; generate one privately with `assembly token`")?)
    } else {
        None
    };
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let host = listener.local_addr()?.to_string();
    let terminal = if let Some(token) = token {
        let auth = BearerAuth::new(vec![(token, "local-learner".into())])?;
        let mut config = Config::local(
            format!("http://{host}"),
            host.clone(),
            Shell {
                program: "/bin/sh".into(),
                args: vec!["-i".into()],
                cwd: workspace,
            },
        );
        config.enabled = true;
        Some(TerminalService::new(config, Arc::new(auth))?)
    } else {
        None
    };
    println!("Assembly: http://{host}");
    println!(
        "Host: {}/{}; lessons target Linux/x86_64.",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    if enabled {
        println!(
            "Local shell enabled, NOT isolated. Use the same private token in the browser. Ctrl-C stops the server and its terminal sessions."
        );
    }
    let router = app(terminal.clone(), assets);
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            if let Err(error) = tokio::signal::ctrl_c().await {
                eprintln!("Shutdown signal listener failed: {error}");
            }
            if let Some(service) = terminal {
                service.shutdown().await;
            }
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn catalog_is_shared_and_terminal_is_off_without_opt_in() {
        let router = app(None, PathBuf::from("nonexistent"));
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/catalog")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            response.headers()[header::CONTENT_SECURITY_POLICY]
                .to_str()
                .unwrap()
                .contains("frame-ancestors 'none'")
        );
        let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body["lessons"].as_array().unwrap().len(),
            catalog::LESSONS.len()
        );
        assert_eq!(body["terminal_enabled"], false);
        assert_eq!(body["runtime"], catalog::RUNTIME);
        for path in [
            "/api/terminal/tickets",
            "/Cargo.toml",
            "/examples/echo.asm",
            "/assets/resh/resh-ui.js",
        ] {
            let response = router
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[tokio::test]
    async fn terminal_tickets_require_auth_and_matching_origin() {
        let mut config = Config::local(
            "http://127.0.0.1:3818".into(),
            "127.0.0.1:3818".into(),
            Shell {
                program: "/bin/sh".into(),
                args: vec!["-i".into()],
                cwd: std::env::current_dir().unwrap(),
            },
        );
        config.enabled = true;
        let token = "a".repeat(64);
        let service = TerminalService::new(
            config,
            Arc::new(BearerAuth::new(vec![(token.clone(), "test".into())]).unwrap()),
        )
        .unwrap();
        let router = app(Some(service.clone()), PathBuf::from("web/resh"));
        let request = |origin: &str, credential: &str| {
            Request::builder()
                .method("POST")
                .uri("/api/terminal/tickets")
                .header("Host", "127.0.0.1:3818")
                .header("Origin", origin)
                .header("Authorization", credential)
                .body(Body::empty())
                .unwrap()
        };
        assert_eq!(
            router
                .clone()
                .oneshot(request("http://127.0.0.1:3818", ""))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let auth = format!("Bearer {token}");
        assert_eq!(
            router
                .clone()
                .oneshot(request("http://evil.example", &auth))
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        let response = router
            .oneshot(request("http://127.0.0.1:3818", &auth))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap()).unwrap();
        assert_eq!(body["ticket"].as_str().unwrap().len(), 64);
        service.shutdown().await;
    }
}
