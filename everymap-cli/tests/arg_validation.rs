//! Argument validation and edge-case tests.
//!
//! Tests argument parsing, coordinate validation, transport mode handling,
//! boundary conditions, and optional argument coverage for all CLI commands.
//!
//! A case either fails before provider work with an exact message, or reaches
//! an in-process loopback server that replays a fixture committed by the
//! owning provider crate. The default run never opens an external socket.

mod common;
use common::*;

use predicates::prelude::*;

/// Removes a command output file when a test finishes.
fn remove_output_file(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
}

// ============================================================
// Route command — coordinate format validation
// ============================================================

#[test]
fn test_route_invalid_origin_format() {
    cli_with_key()
        .args([
            "route",
            "--origin",
            "badformat",
            "--destination",
            BERLIN_COORDS,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("Invalid origin"));
}

#[test]
fn test_route_invalid_destination_format() {
    cli_with_key()
        .args([
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            "nocoords",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("Invalid destination"));
}

#[test]
fn test_route_invalid_origin_non_numeric() {
    cli_with_key()
        .args([
            "route",
            "--origin",
            "abc,def",
            "--destination",
            BERLIN_COORDS,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("Invalid origin"));
}

// ============================================================
// Route command — transport mode and negative longitude
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_negative_longitude() {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "route",
            "--origin",
            NYC_COORDS,
            "--destination",
            BOSTON_COORDS,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(format!(
            "\"points\":{OSRM_ROUTE_POINT_COUNT}"
        )));
}

/// A transport mode the OSRM service has no profile for falls back to driving;
/// every mode still returns the recorded route with its nine-point geometry.
async fn assert_transport_mode_round_trips(transport_mode: &str) {
    let server = fixture_server(OSRM_ROUTE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_OSRM, &server.uri())
        .args([
            "route",
            "--origin",
            BERLIN_COORDS,
            "--destination",
            PARIS_COORDS,
            "--transport",
            transport_mode,
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(format!(
            "\"points\":{OSRM_ROUTE_POINT_COUNT}"
        )));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_car() {
    assert_transport_mode_round_trips("car").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_truck() {
    assert_transport_mode_round_trips("truck").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_pedestrian() {
    assert_transport_mode_round_trips("pedestrian").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_bicycle() {
    assert_transport_mode_round_trips("bicycle").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_scooter() {
    assert_transport_mode_round_trips("scooter").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_bus() {
    assert_transport_mode_round_trips("bus").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_taxi() {
    assert_transport_mode_round_trips("taxi").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_route_transport_unknown_falls_back_to_car() {
    assert_transport_mode_round_trips("unicycle").await;
}

// ============================================================
// Tour command — edge cases
// ============================================================

#[test]
fn test_tour_single_stop_error() {
    cli_with_key()
        .args(["tour", "--stops", BERLIN_COORDS])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("At least 2 stops required"));
}

#[test]
fn test_tour_three_stops() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_GOOGLE,
            "tour",
            "--stops",
            BERLIN_COORDS,
            PARIS_COORDS,
            NYC_COORDS,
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
fn test_tour_invalid_stop_format() {
    cli_with_key()
        .args(["tour", "--stops", "badformat", BERLIN_COORDS])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("At least 2 stops required"));
}

#[test]
fn test_tour_invalid_coords_all_filtered() {
    cli_with_key()
        .args(["tour", "--stops", "badformat", "alsobad"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("At least 2 stops required"));
}

// ============================================================
// Match-route command — edge cases
// ============================================================

#[test]
fn test_match_route_empty_trace() {
    cli_with_key()
        .args(["match-route", "--trace", ""])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("No valid coordinates"));
}

#[test]
fn test_match_route_invalid_trace() {
    cli_with_key()
        .args(["match-route", "--trace", "invalid;alsobad"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("No valid coordinates"));
}

#[test]
fn test_match_route_mixed_valid_invalid() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_MAPQUEST,
            "match-route",
            "--trace",
            "52.5,13.3;invalid;53.0,14.0",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_MAPQUEST,
            "map matching",
        )));
}

#[test]
fn test_match_route_single_point() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_MAPQUEST,
            "match-route",
            "--trace",
            BERLIN_COORDS,
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_MAPQUEST,
            "map matching",
        )));
}

#[test]
fn test_match_route_many_points() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_MAPQUEST,
            "match-route",
            "--trace",
            "52.5,13.3;52.6,13.4;52.7,13.5;52.8,13.6;52.9,13.7",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_MAPQUEST,
            "map matching",
        )));
}

#[test]
fn test_match_route_negative_longitude() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_MAPQUEST,
            "match-route",
            "--trace",
            TRACE_NYC,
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
// Isoline command — range parameter
// ============================================================

#[test]
fn test_isoline_custom_range() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_GOOGLE,
            "isoline",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
            "--range",
            "5000",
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
fn test_isoline_zero_range() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_GOOGLE,
            "isoline",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
            "--range",
            "0",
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
fn test_isoline_requires_lng() {
    cli_with_key()
        .args(["isoline", "--lat", BERLIN_LAT])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lng"));
}

// ============================================================
// Tile command — edge cases
// ============================================================

#[test]
fn test_tile_missing_z() {
    cli_with_key()
        .args(["tile", "--x", TILE_X, "--y", TILE_Y])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--z"));
}

#[test]
fn test_tile_missing_x() {
    cli_with_key()
        .args(["tile", "--z", TILE_Z, "--y", TILE_Y])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--x"));
}

#[test]
fn test_tile_missing_y() {
    cli_with_key()
        .args(["tile", "--z", TILE_Z, "--x", TILE_X])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--y"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_tile_zero_zoom() {
    let server = fixture_server(RASTER_TILE_FIXTURE).await;
    let output = temporary_output_path("arg-validation-zero-zoom.png");
    remove_output_file(&output);
    let url_template = format!("{}/{{z}}/{{x}}/{{y}}.png", server.uri());
    cli()
        .args([
            "--provider",
            PROVIDER_URL_TEMPLATE_RASTER,
            "tile",
            "--z",
            "0",
            "--x",
            "0",
            "--y",
            "0",
            "--url-template",
            &url_template,
            "--output-file",
            output.to_str().unwrap(),
        ])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Saved tile to"));
    remove_output_file(&output);
}

#[test]
fn test_tile_large_values() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_GOOGLE,
            "tile",
            "--z",
            "22",
            "--x",
            "4000000",
            "--y",
            "3000000",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_GOOGLE,
            "tiling",
        )));
}

// ============================================================
// Map-image command — zoom parameter
// ============================================================

#[test]
fn test_map_image_default_zoom() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_RADAR,
            "map-image",
            "--lat",
            BERLIN_LAT,
            "--lng",
            BERLIN_LNG,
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
fn test_map_image_requires_lng() {
    cli_with_key()
        .args(["map-image", "--lat", BERLIN_LAT])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .stderr(predicate::str::contains("--lng"));
}

#[test]
fn test_map_image_negative_longitude() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_RADAR,
            "map-image",
            "--lat",
            NYC_LAT,
            "--lng=-74.01",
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

// ============================================================
// Attributes command — optional arguments
// ============================================================

#[test]
fn test_attributes_no_bbox() {
    cli_with_key()
        .args(["--provider", PROVIDER_TOMTOM, "attributes"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

#[test]
fn test_attributes_with_layer() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
            "--layer",
            "segments",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

#[test]
fn test_attributes_with_format() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
            "--format",
            "geojson",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

#[test]
fn test_attributes_with_ids() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
            "--ids",
            "id1",
            "id2",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

#[test]
fn test_attributes_with_include() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
            "--include",
            "speedLimit,roadClass",
        ])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(unsupported_domain_msg(
            PROVIDER_TOMTOM,
            "attributes",
        )));
}

#[test]
fn test_attributes_all_optional_args() {
    cli_with_key()
        .args([
            "--provider",
            PROVIDER_TOMTOM,
            "attributes",
            "--bbox",
            BERLIN_BBOX,
            "--layer",
            "roads",
            "--format",
            "json",
            "--ids",
            "id1",
            "id2",
            "id3",
            "--include",
            "speedLimit,roadClass,functionalClass",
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
// Reverse-geocode — negative longitude
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_reverse_geocode_negative_longitude() {
    let server = fixture_server(PHOTON_REVERSE_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["reverse-geocode", "--lat", NYC_LAT, "--lng=-74.01"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\"results\""))
        .stdout(predicate::str::contains(FIXTURE_LATITUDE));
}

// ============================================================
// Geocode — multiple words in query
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_geocode_multi_word_query() {
    let server = fixture_server(PHOTON_SEARCH_FIXTURE).await;
    cli_for_deployment_url(PROVIDER_PHOTON, &server.uri())
        .args(["geocode", "Brandenburg Gate Berlin"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\"results\""))
        .stdout(predicate::str::contains(FIXTURE_LONGITUDE));
}
