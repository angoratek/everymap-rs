//! End-to-end CLI integration tests.
//!
//! Validation tests fail before any provider work, and the success paths run
//! against an in-process loopback server that replays a fixture committed by
//! the owning provider crate. The default run never opens an external socket.

mod common;
use common::*;

use predicates::prelude::*;

/// The provider list every build with the default features carries, in the
/// order the registry reports it.
const SUPPORTED_PROVIDER_LIST: &str = "Supported providers: here, google, tomtom, \
     mapbox, radar, mapquest, photon, osrm, valhalla, url-template-raster, \
     url-template-vector";

/// Removes a command output file when a test finishes.
fn remove_output_file(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
}

// ============================================================
// Provider validation tests
// ============================================================

#[test]
fn test_unsupported_provider() {
    cli()
        .args([
            "--provider",
            "invalid",
            "--api-key",
            TEST_API_KEY,
            "geocode",
            QUERY_BERLIN,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("Unsupported provider 'invalid'"))
        .stderr(predicate::str::contains(SUPPORTED_PROVIDER_LIST));
}

/// Every advertised provider is accepted by the registry. An invalid origin
/// is refused before the router is called, so the assertion is deterministic
/// and no provider is reached.
#[test]
fn test_supported_providers() {
    for provider in ALL_PROVIDERS {
        cli_with_key()
            .args([
                "--provider",
                provider,
                "route",
                "--origin",
                "not-a-coordinate",
                "--destination",
                BERLIN_COORDS,
            ])
            .assert()
            .failure()
            .code(1)
            .stderr(predicate::str::contains("Invalid origin"))
            .stderr(predicate::str::contains(ERR_UNSUPPORTED_PROVIDER).not());
    }
}

#[test]
fn test_default_provider_is_here() {
    cli()
        .args(["--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("[default: here]"));
}

#[test]
fn test_missing_api_key_no_env() {
    cli()
        .args(["--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("--api-key"));
}

// ============================================================
// Geocode command tests
// ============================================================

#[test]
fn test_geocode_requires_query() {
    cli_with_key()
        .arg("geocode")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("<QUERY>"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_geocode_with_query() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE))
        .stdout(predicate::str::contains(FIXTURE_LONGITUDE));
}

// ============================================================
// Reverse geocode command tests
// ============================================================

#[test]
fn test_reverse_geocode_requires_lat() {
    cli_with_key()
        .args(["reverse-geocode", "--lng", BERLIN_LNG])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lat"));
}

#[test]
fn test_reverse_geocode_requires_lng() {
    cli_with_key()
        .args(["reverse-geocode", "--lat", BERLIN_LAT])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lng"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_reverse_geocode_with_coords() {
    let server = fixture_server(PHOTON_REVERSE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["reverse-geocode", "--lat", BERLIN_LAT, "--lng", BERLIN_LNG])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE))
        .stdout(predicate::str::contains(FIXTURE_LONGITUDE));
}

// ============================================================
// Route command tests
// ============================================================

#[test]
fn test_route_requires_origin() {
    cli_with_key()
        .args(["route", "--destination", BERLIN_COORDS])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--origin"));
}

#[test]
fn test_route_requires_destination() {
    cli_with_key()
        .args(["route", "--origin", BERLIN_COORDS])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--destination"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_with_valid_args() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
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
        )))
        .stdout(predicate::str::contains(format!(
            "\"distance_m\":{OSRM_ROUTE_DISTANCE_METRES}"
        )));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_with_transport_mode() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            PARIS_COORDS,
            "--transport",
            "bicycle",
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(format!(
            "\"points\":{OSRM_ROUTE_POINT_COUNT}"
        )));
}

// ============================================================
// Traffic command tests
// ============================================================

#[test]
fn test_traffic_requires_lat() {
    cli_with_key()
        .args(["traffic", "--lng", BERLIN_LNG])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lat"));
}

#[test]
fn test_traffic_with_coords() {
    cli_with_key()
        .args([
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

// ============================================================
// Isoline command tests
// ============================================================

#[test]
fn test_isoline_requires_lat() {
    cli_with_key()
        .args(["isoline", "--lng", BERLIN_LNG])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lat"));
}

#[test]
fn test_isoline_with_default_range() {
    cli_with_key()
        .args([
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

// ============================================================
// Match route command tests
// ============================================================

#[test]
fn test_match_route_requires_trace() {
    cli_with_key()
        .arg("match-route")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--trace"));
}

#[test]
fn test_match_route_with_trace() {
    cli_with_key()
        .args([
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
// Tour command tests
// ============================================================

#[test]
fn test_tour_requires_stops() {
    cli_with_key()
        .arg("tour")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("At least 2 stops required"));
}

#[test]
fn test_tour_with_stops() {
    cli_with_key()
        .args([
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

// ============================================================
// Tile command tests
// ============================================================

#[test]
fn test_tile_requires_args() {
    cli_with_key()
        .arg("tile")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_tile_with_xyz() {
    let server = fixture_server(RASTER_TILE_FIXTURE).await;
    let output = temporary_output_path("integration-tile.png");
    remove_output_file(&output);
    let url_template = format!("{}/{{z}}/{{x}}/{{y}}.png", server.uri());
    cli()
        .args([
            "--provider",
            PROVIDER_URL_TEMPLATE_RASTER,
            "tile",
            "--z",
            TILE_Z,
            "--x",
            TILE_X,
            "--y",
            TILE_Y,
            "--url-template",
            &url_template,
            "--output-file",
            output.to_str().unwrap(),
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Saved tile to"));
    assert_eq!(
        std::fs::read(&output).expect("the tile command writes its output"),
        fixture_bytes(RASTER_TILE_FIXTURE)
    );
    remove_output_file(&output);
}

// ============================================================
// Map image command tests
// ============================================================

#[test]
fn test_map_image_requires_lat() {
    cli_with_key()
        .args(["map-image", "--lng", BERLIN_LNG])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lat"));
}

#[test]
fn test_map_image_with_coords() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_RADAR,
            "map-image",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
            "--zoom",
            "14",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_RADAR,
            "imaging",
        )));
}

#[test]
fn test_map_image_with_width_height() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_RADAR,
            "map-image",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
            "--width",
            "1024",
            "--height",
            "768",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_RADAR,
            "imaging",
        )));
}

// ============================================================
// Attributes command tests
// ============================================================

#[test]
fn test_attributes_with_bbox() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

// ============================================================
// Output format tests
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_json() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "json", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_output_format_pretty() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--output", "pretty", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\n  \"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

// ============================================================
// Verbose flag tests
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_verbose_flag() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["--verbose", "geocode", QUERY_BERLIN])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

// ============================================================
// Help output tests
// ============================================================

#[test]
fn test_help_shows_provider_options() {
    cli()
        .args(["--help"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("provider"));
}

#[test]
fn test_help_shows_all_commands() {
    let output = cli().args(["--help"]).assert().success();

    let stdout = std::str::from_utf8(&output.get_output().stdout).unwrap();
    assert!(stdout.contains("geocode"));
    assert!(stdout.contains("reverse-geocode"));
    assert!(stdout.contains("route"));
    assert!(stdout.contains("traffic"));
    assert!(stdout.contains("position"));
    assert!(stdout.contains("isoline"));
    assert!(stdout.contains("match-route"));
    assert!(stdout.contains("tour"));
    assert!(stdout.contains("tile"));
    assert!(stdout.contains("attributes"));
    assert!(stdout.contains("map-image"));
}
