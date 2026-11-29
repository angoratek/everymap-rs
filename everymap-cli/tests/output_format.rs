//! Output format, display flag, and help/version tests.
//!
//! Tests --output json/pretty/summary, invalid format fallback,
//! -v short form, --api-key-param, --version, and per-subcommand help.
//!
//! The rendering cases run against an in-process loopback server that replays
//! a fixture committed by the owning provider crate. Every assertion reads the
//! rendered value, so a change to the fixture or the formatter fails the test.

mod common;
use common::*;

use predicates::prelude::*;

// ============================================================
// Output format — summary
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_summary() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "summary", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("38.579000"))
        .stdout(predicate::str::contains("-121.493000"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_summary_route() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "--output",
            "summary",
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            PARIS_COORDS,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Route 1: 1.3 km, 3 min"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_summary_reverse_geocode() {
    let server = fixture_server(PHOTON_REVERSE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args([
            "--output",
            "summary",
            "reverse-geocode",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("38.579000"));
}

#[test]
fn test_output_format_summary_traffic() {
    cli_with_key()
        .args([
            "--output",
            "summary",
            "--provider",
            PROVIDER_GOOGLE,
            "traffic",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_GOOGLE,
            "traffic",
        )));
}

#[test]
fn test_output_format_summary_isoline() {
    cli_with_key()
        .args([
            "--output",
            "summary",
            "--provider",
            PROVIDER_GOOGLE,
            "isoline",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_GOOGLE,
            "isoline",
        )));
}

#[test]
fn test_output_format_summary_tour() {
    cli_with_key()
        .args([
            "--output",
            "summary",
            "--provider",
            PROVIDER_GOOGLE,
            "tour",
            "--stops",
            BERLIN_COORDS,
            PARIS_COORDS,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_GOOGLE,
            "tour",
        )));
}

#[test]
fn test_output_format_summary_match_route() {
    cli_with_key()
        .args([
            "--output",
            "summary",
            "--provider",
            PROVIDER_MAPQUEST,
            "match-route",
            "--trace",
            TRACE_BERLIN,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_MAPQUEST,
            "map matching",
        )));
}

// ============================================================
// Output format — invalid falls back to JSON
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_invalid_falls_back() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "xml", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("{\"results\":"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_empty_string() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("{\"results\":"));
}

// ============================================================
// Verbose flag — short form
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_verbose_short_flag() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["-v", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_verbose_short_flag_route() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "-v",
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            PARIS_COORDS,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(format!(
            "\"points\":{OSRM_ROUTE_POINT_COUNT}"
        )));
}

// ============================================================
// API key parameter override
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_api_key_param_override() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--api-key-param", "custom_key", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

#[test]
fn test_api_key_param_is_accepted_before_provider_work() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_OSRM,
            "--api-key-param",
            "my_custom_param",
            "geocode",
            QUERY_BERLIN,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_OSRM,
            "geocoding",
        )));
}

// ============================================================
// Version flag
// ============================================================

#[test]
fn test_version_flag() {
    cli()
        .args(["--version"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("everymap"));
}

// ============================================================
// Subcommand help output
// ============================================================

#[test]
fn test_geocode_help() {
    cli()
        .args(["geocode", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("<QUERY>"))
        .stdout(predicate::str::contains("Geocode"));
}

#[test]
fn test_reverse_geocode_help() {
    cli()
        .args(["reverse-geocode", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--lat"))
        .stdout(predicate::str::contains("--lng"));
}

#[test]
fn test_route_help() {
    cli()
        .args(["route", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--origin"))
        .stdout(predicate::str::contains("--destination"))
        .stdout(predicate::str::contains("--transport"));
}

#[test]
fn test_traffic_help() {
    cli()
        .args(["traffic", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--lat"))
        .stdout(predicate::str::contains("--lng"));
}

#[test]
fn test_isoline_help() {
    cli()
        .args(["isoline", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--range"))
        .stdout(predicate::str::contains("--lat"))
        .stdout(predicate::str::contains("--lng"));
}

#[test]
fn test_match_route_help() {
    cli()
        .args(["match-route", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--trace"));
}

#[test]
fn test_tour_help() {
    cli()
        .args(["tour", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--stops"));
}

#[test]
fn test_tile_help() {
    cli()
        .args(["tile", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--z"))
        .stdout(predicate::str::contains("--x"))
        .stdout(predicate::str::contains("--y"));
}

#[test]
fn test_attributes_help() {
    cli()
        .args(["attributes", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--bbox"))
        .stdout(predicate::str::contains("--layer"))
        .stdout(predicate::str::contains("--format"))
        .stdout(predicate::str::contains("--ids"))
        .stdout(predicate::str::contains("--include"));
}

#[test]
fn test_map_image_help() {
    cli()
        .args(["map-image", "--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--lat"))
        .stdout(predicate::str::contains("--lng"))
        .stdout(predicate::str::contains("--zoom"));
}

// ============================================================
// Output format combinations with the recorded payloads
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_json_route() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "--output",
            "json",
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            PARIS_COORDS,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(format!(
            "\"points\":{OSRM_ROUTE_POINT_COUNT}"
        )));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_pretty_geocode() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "pretty", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\n  \"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_summary_geocode() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "summary", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("38.579000"));
}

// ============================================================
// Global flags combined with commands
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_verbose_with_summary_output() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["-v", "--output", "summary", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("38.579000"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_verbose_with_pretty_output() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--verbose", "--output", "pretty", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\n  \"results\""));
}
