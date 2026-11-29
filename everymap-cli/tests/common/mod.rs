//! Shared constants and helpers for CLI integration tests.
//!
//! Centralizes all hardcoded values so they can be changed in one place
//! and easily varied for broader coverage. Each constant is named by
//! its semantic purpose, not its numeric value.
//!
//! Note: `#[allow(dead_code)]` is needed because each test binary only
//! imports a subset of these constants.

#![allow(dead_code)]

use assert_cmd::Command;
use std::path::PathBuf;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

// ============================================================
// API keys
// ============================================================

/// Dummy API key used for argument-parsing tests (not a real key).
pub const TEST_API_KEY: &str = "test";

// ============================================================
// Provider names
// ============================================================

pub const PROVIDER_HERE: &str = "here";
pub const PROVIDER_GOOGLE: &str = "google";
pub const PROVIDER_TOMTOM: &str = "tomtom";
pub const PROVIDER_MAPBOX: &str = "mapbox";
pub const PROVIDER_RADAR: &str = "radar";
pub const PROVIDER_MAPQUEST: &str = "mapquest";
pub const PROVIDER_PHOTON: &str = "photon";
pub const PROVIDER_OSRM: &str = "osrm";
pub const PROVIDER_VALHALLA: &str = "valhalla";
pub const PROVIDER_URL_TEMPLATE_RASTER: &str = "url-template-raster";
pub const PROVIDER_URL_TEMPLATE_VECTOR: &str = "url-template-vector";

/// All supported provider names, in registry order.
pub const ALL_PROVIDERS: &[&str] = &[
    PROVIDER_HERE,
    PROVIDER_GOOGLE,
    PROVIDER_TOMTOM,
    PROVIDER_MAPBOX,
    PROVIDER_RADAR,
    PROVIDER_MAPQUEST,
    PROVIDER_PHOTON,
    PROVIDER_OSRM,
    PROVIDER_VALHALLA,
    PROVIDER_URL_TEMPLATE_RASTER,
    PROVIDER_URL_TEMPLATE_VECTOR,
];

// ============================================================
// Geographic coordinates
// ============================================================

/// Berlin (Brandenburg Gate area) — primary test coordinate.
pub const BERLIN_LAT: &str = "52.5";
pub const BERLIN_LNG: &str = "13.3";
/// Combined "lat,lng" for route/tour arguments.
pub const BERLIN_COORDS: &str = "52.5,13.3";

/// Second point near Berlin — used in traces, multi-stop tours.
pub const BERLIN2_COORDS: &str = "52.6,13.4";

/// Paris — used as route destination.
pub const PARIS_COORDS: &str = "48.8,2.3";

/// New York City — test coordinate with correct negative longitude.
pub const NYC_LAT: &str = "40.71";
pub const NYC_LNG: &str = "-74.01";
pub const NYC_COORDS: &str = "40.71,-74.01";

/// NYC with positive lng — for `--lng` flag tests that don't use `=` syntax.
/// Geographically wrong but avoids CLI negative-arg parsing issues for simple tests.
pub const NYC_LAT_POSLNG: &str = "40.71";
pub const NYC_LNG_POS: &str = "74.0";

/// Boston — used as route destination.
pub const BOSTON_COORDS: &str = "42.36,-71.06";

// ============================================================
// Bounding boxes
// ============================================================

/// Berlin area bounding box (south,west;north,east).
pub const BERLIN_BBOX: &str = "52.4,13.2;52.6,13.5";

// ============================================================
// Tile coordinates (HERE Vector Tile API v2 tiling scheme)
// ============================================================

/// Berlin area at zoom 14 in HERE's own tiling scheme.
pub const HERE_TILE_Z: &str = "14";
pub const HERE_TILE_X: &str = "4494";
pub const HERE_TILE_Y: &str = "2832";

/// Standard web Mercator tile coords (Slippy map, used by TomTom/MapBox).
pub const TILE_Z: &str = "14";
pub const TILE_X: &str = "8800";
pub const TILE_Y: &str = "5374";

// ============================================================
// Query strings
// ============================================================

pub const QUERY_BERLIN: &str = "Berlin";
pub const QUERY_NYC: &str = "New York";

// ============================================================
// Trace strings
// ============================================================

/// Standard 2-point trace near Berlin.
pub const TRACE_BERLIN: &str = "52.5,13.3;52.6,13.4";

/// 2-point trace near NYC (correct negative longitudes).
pub const TRACE_NYC: &str = "40.71,-74.01;40.72,-74.00";

// ============================================================
// Transport modes
// ============================================================

pub const TRANSPORT_CAR: &str = "car";

// ============================================================
// CLI helpers
// ============================================================

/// Create a CLI `Command` for the everymap binary.
pub fn cli() -> Command {
    Command::cargo_bin("everymap").unwrap()
}

/// Build a base CLI command with `--api-key` set to the test dummy key.
///
/// Use this for most tests that need to get past the "API key required" check.
pub fn cli_with_key() -> Command {
    let mut cmd = cli();
    cmd.arg("--api-key").arg(TEST_API_KEY);
    cmd
}

/// Build a CLI command with `EVERYMAP_API_KEY` env var removed.
///
/// Use this for tests that verify the "API key required" error path.
/// Removes the env var that clap reads for `--api-key` so the CLI
/// actually sees a missing key.
pub fn cli_no_key_env() -> Command {
    let mut cmd = cli();
    cmd.env_remove("EVERYMAP_API_KEY");
    cmd
}

/// Build a CLI command with no API key available from any source.
///
/// Removes `EVERYMAP_API_KEY` env var and sets `HOME` to a temp directory
/// so `~/.everymap/config.toml` won't be found. This forces the
/// "API key required" error path.
pub fn cli_no_key() -> Command {
    let mut cmd = cli();
    cmd.env_remove("EVERYMAP_API_KEY")
        .env("HOME", "/tmp/everymap-test-no-config");
    cmd
}

// ============================================================
// Predicate / assertion string constants
// ============================================================

/// Stderr substring when a domain is not available for a provider.
pub const ERR_NOT_SUPPORTED: &str = "not supported by this provider";

/// Stderr substring prefix for unsupported domain stubs.
/// Use with format!: `format!("{} does not support {}", provider, domain)`
pub const ERR_DOES_NOT_SUPPORT_PREFIX: &str = "does not support";

/// Stderr substring when provider name is invalid.
pub const ERR_UNSUPPORTED_PROVIDER: &str = "Unsupported provider";

/// Stderr substring when API key is missing.
pub const ERR_API_KEY_REQUIRED: &str = "API key required";

/// Build the "provider does not support domain" error string.
pub fn unsupported_domain_msg(provider: &str, domain: &str) -> String {
    format!("{} does not support {}", provider, domain)
}

// ============================================================
// Committed fixtures and in-process servers
// ============================================================

/// Photon forward-search payload recorded by the Photon provider's contract
/// tests. The CLI tests replay the same committed document over a loopback
/// server, so the payload's provenance stays with the provider crate.
pub const PHOTON_SEARCH_FIXTURE: &str =
    "everymap-providers-photon/tests/fixtures/search_sacramento.json";

/// Photon reverse-geocode payload, from the same recorded set.
pub const PHOTON_REVERSE_FIXTURE: &str =
    "everymap-providers-photon/tests/fixtures/reverse_sacramento.json";

/// OSRM route payload recorded by the OSRM provider's contract tests.
pub const OSRM_ROUTE_FIXTURE: &str = "everymap-providers-osrm/tests/fixtures/sacramento_route.json";

/// Valhalla route payload recorded by the Valhalla provider's contract tests.
pub const VALHALLA_ROUTE_FIXTURE: &str =
    "everymap-providers-valhalla/tests/fixtures/route_sacramento.json";

/// Raster tile payload recorded by the URL-template raster provider's tests.
pub const RASTER_TILE_FIXTURE: &str =
    "everymap-providers-url-template-raster/tests/fixtures/sample_tile.png";

/// The latitude every recorded fixture decodes to.
pub const FIXTURE_LATITUDE: &str = "38.579";

/// The longitude every recorded fixture decodes to.
pub const FIXTURE_LONGITUDE: &str = "-121.493";

/// The point count in the recorded OSRM route geometry.
pub const OSRM_ROUTE_POINT_COUNT: usize = 9;

/// The recorded OSRM route distance in metres.
pub const OSRM_ROUTE_DISTANCE_METRES: f64 = 1302.3;

/// Reads one fixture committed under another workspace crate's `tests/fixtures`.
pub fn fixture_bytes(relative_path: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative_path);
    std::fs::read(&path)
        .unwrap_or_else(|error| panic!("cannot read fixture {}: {error}", path.display()))
}

/// Prefix every verbose request log line carries on stderr.
pub const VERBOSE_LINE_PREFIX: &str = "[VERBOSE]";

/// HTTP method the GET-based fixtures are recorded for.
pub const FIXTURE_METHOD_GET: &str = "GET";

/// HTTP method a Valhalla deployment answers route requests with.
pub const FIXTURE_METHOD_POST: &str = "POST";

/// Starts a loopback server that answers every GET with one fixture.
///
/// The CLI reaches it through a keyless provider's deployment-URL credential,
/// so the default test run never opens an external socket.
pub async fn fixture_server(relative_fixture: &str) -> MockServer {
    fixture_server_for_method(FIXTURE_METHOD_GET, relative_fixture).await
}

/// Starts a loopback server that answers every request in `request_method`
/// with one fixture.
///
/// The CLI reaches it through a keyless provider's deployment-URL credential,
/// so the default test run never opens an external socket.
pub async fn fixture_server_for_method(request_method: &str, relative_fixture: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method(request_method))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(fixture_bytes(relative_fixture)))
        .mount(&server)
        .await;
    server
}

/// Builds a CLI command for a keyless provider whose credential slot carries
/// the loopback server's base URL.
pub fn cli_for_deployment_url(provider: &str, base_url: &str) -> Command {
    let mut cmd = cli();
    cmd.args(["--provider", provider, "--api-key", base_url]);
    cmd
}

/// Returns a unique path for a command that writes an output file.
pub fn temporary_output_path(file_name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("everymap-cli-{}-{file_name}", std::process::id()))
}
