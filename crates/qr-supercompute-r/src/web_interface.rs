//! `060_applications/60_claude-code/SupercomputeR/src/WebInterface.jl`
//! (module `WebInterface`): the Genie.jl web application.
//!
//! Genie is a heavy-ecosystem dependency and no server is started here.
//! Per the task design, this module is the route/table surface without a
//! live server: the full route table the source's `setup_*_routes`
//! functions registered, the API documentation structure, and the demo
//! dashboard HTML builders. Dispatch is a pure function over the table
//! that reports `server_not_running` for matched routes — it never
//! pretends a request was served.

use std::collections::BTreeMap;

/// One route in the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub method: String,
    pub path: String,
    pub handler: String,
    pub description: String,
}

fn route(method: &str, path: &str, handler: &str, description: &str) -> Route {
    Route {
        method: method.into(),
        path: path.into(),
        handler: handler.into(),
        description: description.into(),
    }
}

/// Julia `WebInterfaceApp`: configuration the source's app carried.
#[derive(Debug, Clone, PartialEq)]
pub struct WebInterfaceApp {
    pub port: i64,
    pub host: String,
    pub routes: Vec<Route>,
    pub server_running: bool,
}
impl Default for WebInterfaceApp {
    fn default() -> Self {
        initialize_web_interface()
    }
}

/// Julia `initialize_web_interface` + all `setup_*_routes`: the complete
/// route table, grouped as the source grouped them (core API, ETD
/// validation, XML transformation, dimensional monitoring, R integration,
/// documentation, websocket-style streaming endpoints).
pub fn initialize_web_interface() -> WebInterfaceApp {
    let routes = vec![
        // Core API routes (setup_core_api_routes).
        route("GET", "/", "home", "Demo dashboard"),
        route("GET", "/api/health", "health_check", "Service health"),
        route(
            "GET",
            "/api/capabilities",
            "capabilities",
            "SupercomputeR capabilities",
        ),
        // ETD validation routes (setup_etd_validation_routes).
        route(
            "POST",
            "/api/etd/validate",
            "handle_etd_validation_request",
            "Validate an ETD claim",
        ),
        route(
            "GET",
            "/api/etd/statistics",
            "etd_statistics",
            "Validation statistics",
        ),
        route(
            "GET",
            "/api/etd/report/:claim_id",
            "etd_report",
            "Validation report for a claim",
        ),
        // XML transformation routes (setup_xml_transformation_routes).
        route(
            "POST",
            "/api/xml/transform",
            "handle_xml_transform_request",
            "Transform XML to data-science format",
        ),
        route(
            "POST",
            "/api/xml/validate",
            "handle_xml_validate_request",
            "Validate XML input",
        ),
        route(
            "GET",
            "/api/xml/statistics",
            "xml_statistics",
            "Transformation statistics",
        ),
        // Dimensional monitoring routes (setup_dimensional_monitoring_routes).
        route(
            "GET",
            "/api/dimensions/snapshot",
            "dimensional_snapshot",
            "Current dimensional snapshot",
        ),
        route(
            "GET",
            "/api/dimensions/health",
            "dimensional_health",
            "Dimensional health metrics",
        ),
        route(
            "GET",
            "/api/dimensions/stream",
            "stream_dimensional_metrics",
            "Streaming dimensional metrics (websocket in the source)",
        ),
        // R integration routes (setup_r_integration_routes).
        route(
            "GET",
            "/api/r/capabilities",
            "showcase_r_capabilities_endpoint",
            "R integration capabilities",
        ),
        route(
            "POST",
            "/api/r/analyze",
            "handle_r_analysis_request",
            "Run an R analysis (FFI boundary)",
        ),
        route(
            "GET",
            "/r-demo",
            "r_integration_demo",
            "R integration demo page",
        ),
        // Documentation routes (setup_documentation_routes).
        route(
            "GET",
            "/api/docs",
            "create_api_documentation",
            "API documentation",
        ),
    ];
    WebInterfaceApp {
        port: 8080,
        host: "0.0.0.0".into(),
        routes,
        server_running: false,
    }
}

/// Find a route by method + path (exact match; `:param` segments match
/// any single segment).
pub fn match_route<'a>(app: &'a WebInterfaceApp, method: &str, path: &str) -> Option<&'a Route> {
    app.routes.iter().find(|r| {
        if r.method != method {
            return false;
        }
        let route_parts: Vec<&str> = r.path.split('/').collect();
        let path_parts: Vec<&str> = path.split('/').collect();
        route_parts.len() == path_parts.len()
            && route_parts
                .iter()
                .zip(path_parts.iter())
                .all(|(rp, pp)| rp.starts_with(':') || rp == pp)
    })
}

/// Pure dispatch over the table: matched routes report that no server is
/// running (the honest state); unmatched paths are a 404 record.
pub fn dispatch(
    app: &WebInterfaceApp,
    method: &str,
    path: &str,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    match match_route(app, method, path) {
        Some(r) => {
            out.insert("status".into(), serde_json::json!(503));
            out.insert("error".into(), serde_json::json!("server_not_running"));
            out.insert("handler".into(), serde_json::json!(r.handler));
            out.insert("detail".into(), serde_json::json!("qr-supercompute-r exposes the route table only; no live server is started by this crate"));
        }
        None => {
            out.insert("status".into(), serde_json::json!(404));
            out.insert("error".into(), serde_json::json!("route_not_found"));
        }
    }
    out
}

/// Julia `create_api_documentation`: endpoint inventory from the table.
pub fn create_api_documentation(app: &WebInterfaceApp) -> BTreeMap<String, serde_json::Value> {
    let endpoints: Vec<serde_json::Value> = app.routes.iter().map(|r| {
        serde_json::json!({"method": r.method, "path": r.path, "handler": r.handler, "description": r.description})
    }).collect();
    let mut out = BTreeMap::new();
    out.insert("title".into(), serde_json::json!("SupercomputeR API"));
    out.insert("version".into(), serde_json::json!("1.0.0"));
    out.insert("endpoints".into(), serde_json::Value::Array(endpoints));
    out.insert("endpoint_count".into(), serde_json::json!(app.routes.len()));
    out
}

/// Julia `create_demo_dashboard_html`: the dashboard page skeleton.
pub fn create_demo_dashboard_html() -> String {
    "<!DOCTYPE html><html><head><title>SupercomputeR Dashboard</title></head><body><h1>SupercomputeR</h1><section id=\"etd-validation\">ETD Validation</section><section id=\"xml-transformation\">XML Transformation</section><section id=\"dimensional-monitoring\">Dimensional Monitoring</section></body></html>".into()
}

/// Julia `create_r_integration_demo_html`.
pub fn create_r_integration_demo_html() -> String {
    "<!DOCTYPE html><html><head><title>SupercomputeR — R Integration</title></head><body><h1>R Integration</h1><p>R is reached through an FFI boundary; see the crate's r_integration module for its capability report.</p></body></html>".into()
}

/// Julia `start_web_server(app; port, host)` — NOT a server start: it
/// records the intended bind in the app and reports that serving is
/// unavailable in this crate. Named `describe_server_start` so no caller
/// can mistake it for a live bind.
pub fn describe_server_start(app: &WebInterfaceApp) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    out.insert("host".into(), serde_json::json!(app.host));
    out.insert("port".into(), serde_json::json!(app.port));
    out.insert("server_running".into(), serde_json::json!(false));
    out.insert(
        "detail".into(),
        serde_json::json!("Genie.jl equivalent is not linked; route table only"),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_table_covers_all_source_groups() {
        let app = initialize_web_interface();
        assert!(app.routes.len() >= 15);
        assert!(match_route(&app, "POST", "/api/etd/validate").is_some());
        assert!(match_route(&app, "GET", "/api/etd/report/DEMO_001").is_some());
        assert!(match_route(&app, "GET", "/api/dimensions/stream").is_some());
        assert!(match_route(&app, "DELETE", "/api/etd/validate").is_none());
        assert!(match_route(&app, "GET", "/nope").is_none());
    }

    #[test]
    fn dispatch_is_honest_about_no_server() {
        let app = initialize_web_interface();
        let hit = dispatch(&app, "GET", "/api/health");
        assert_eq!(hit["status"], serde_json::json!(503));
        assert_eq!(hit["error"], serde_json::json!("server_not_running"));
        let miss = dispatch(&app, "GET", "/missing");
        assert_eq!(miss["status"], serde_json::json!(404));
    }

    #[test]
    fn documentation_and_pages() {
        let app = initialize_web_interface();
        let docs = create_api_documentation(&app);
        assert_eq!(docs["endpoint_count"], serde_json::json!(app.routes.len()));
        assert!(create_demo_dashboard_html().contains("SupercomputeR"));
        assert!(create_r_integration_demo_html().contains("R Integration"));
        let start = describe_server_start(&app);
        assert_eq!(start["server_running"], serde_json::json!(false));
        assert_eq!(start["port"], serde_json::json!(8080));
    }
}
