//! Verbose output for the keyless providers.
//!
//! Each case replays a fixture committed by the owning provider crate over a
//! loopback server and runs the same request twice: once with `--verbose`,
//! asserting the request is logged, and once without, asserting it is not.
//! The default run never opens an external socket.

mod common;
use common::*;

use predicates::prelude::*;

/// One keyless provider's request, the fixture its client receives and the
/// HTTP method the client sends.
struct KeylessVerboseCase {
    provider: &'static str,
    fixture: &'static str,
    method: &'static str,
    arguments: &'static [&'static str],
}

/// Photon forward geocoding, recorded by the Photon provider's contract tests.
const PHOTON_CASE: KeylessVerboseCase = KeylessVerboseCase {
    provider: PROVIDER_PHOTON,
    fixture: PHOTON_SEARCH_FIXTURE,
    method: FIXTURE_METHOD_GET,
    arguments: &["geocode", QUERY_BERLIN],
};

/// OSRM routing, recorded by the OSRM provider's contract tests.
const OSRM_CASE: KeylessVerboseCase = KeylessVerboseCase {
    provider: PROVIDER_OSRM,
    fixture: OSRM_ROUTE_FIXTURE,
    method: FIXTURE_METHOD_GET,
    arguments: &[
        "route",
        "--origin",
        BERLIN_COORDS,
        "--destination",
        PARIS_COORDS,
    ],
};

/// Valhalla routing, recorded by the Valhalla provider's contract tests.
const VALHALLA_CASE: KeylessVerboseCase = KeylessVerboseCase {
    provider: PROVIDER_VALHALLA,
    fixture: VALHALLA_ROUTE_FIXTURE,
    method: FIXTURE_METHOD_POST,
    arguments: &[
        "route",
        "--origin",
        BERLIN_COORDS,
        "--destination",
        PARIS_COORDS,
    ],
};

/// Runs one keyless request with and without `--verbose`, asserting the flag
/// controls whether the client logs the request.
async fn assert_verbose_controls_logging(case: &KeylessVerboseCase) {
    let server = fixture_server_for_method(case.method, case.fixture).await;
    let base_url = server.uri();

    cli_for_deployment_url(case.provider, &base_url)
        .arg("--verbose")
        .args(case.arguments)
        .assert()
        .success()
        .code(0)
        .stderr(predicate::str::contains(VERBOSE_LINE_PREFIX));

    cli_for_deployment_url(case.provider, &base_url)
        .args(case.arguments)
        .assert()
        .success()
        .code(0)
        .stderr(predicate::str::contains(VERBOSE_LINE_PREFIX).not());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_photon_verbose_controls_request_logging() {
    assert_verbose_controls_logging(&PHOTON_CASE).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_osrm_verbose_controls_request_logging() {
    assert_verbose_controls_logging(&OSRM_CASE).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_valhalla_verbose_controls_request_logging() {
    assert_verbose_controls_logging(&VALHALLA_CASE).await;
}
