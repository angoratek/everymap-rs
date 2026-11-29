//! Contract tests of the HERE raster tile provider against a wiremock server
//! that replays a committed PNG fixture.
//!
//! The harness asserts the documented `{z}/{x}/{y}/{size}/{format}` path for
//! both resolutions and both image formats, that the `apiKey` credential
//! travels as the documented query parameter and never reaches an observed
//! URL or an error's text, and that the committed fixture replays without a
//! live service. Every request targets the in-process server; no test reaches
//! an external service.

use everymap_core::auth::ApiKeyProvider;
use everymap_core::client::{
    RequestObservation, RequestObserver, ResponseObservation, REDACTED_VALUE,
};
use everymap_core::domains::tiling::{
    RasterImageFormat, RasterTileProvider, RasterTileRequest, RasterTileResolution,
};
use everymap_core::error::EveryMapError;
use everymap_core::provider::ServedContract;
use everymap_providers_here::client::HereClient;
use everymap_providers_here::domain::raster_tiles::HERE_RASTER_MAXIMUM_ZOOM_LEVEL;
use everymap_providers_here::{HereRasterTileProvider, HERE_API_KEY_QUERY_PARAMETER};
use std::sync::{Arc, Mutex};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The credential the tests configure; a request carrying it is the contract.
const TEST_API_KEY: &str = "here-raster-test-key";

/// The eight-byte PNG signature the committed fixture must start with.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Reads the committed PNG fixture.
fn fixture_bytes() -> Vec<u8> {
    let fixture_path = format!(
        "{}/tests/fixtures/raster_tile.png",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(fixture_path).expect("the fixture must be readable")
}

/// A client carrying the test credential under HERE's documented parameter.
fn client() -> Arc<HereClient> {
    let auth = Arc::new(ApiKeyProvider::new(
        TEST_API_KEY.to_string(),
        HERE_API_KEY_QUERY_PARAMETER.to_string(),
    ));
    Arc::new(HereClient::new(auth))
}

/// A client whose every attempt is reported to `observer`.
fn client_with_observer(observer: Arc<RecordingObserver>) -> Arc<HereClient> {
    let auth = Arc::new(ApiKeyProvider::new(
        TEST_API_KEY.to_string(),
        HERE_API_KEY_QUERY_PARAMETER.to_string(),
    ));
    let mut client = HereClient::new(auth);
    let observer: Arc<dyn RequestObserver> = observer;
    client.set_observer(observer);
    Arc::new(client)
}

/// A provider pointed at the in-process server's map-content base.
fn provider_for(server: &MockServer) -> HereRasterTileProvider {
    HereRasterTileProvider::with_base_url(client(), format!("{}/v3/base/mc", server.uri()))
}

/// One request as the shared client reported it.
#[derive(Default)]
struct RecordingObserver {
    urls: Mutex<Vec<String>>,
}

impl RecordingObserver {
    fn urls(&self) -> Vec<String> {
        self.urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

impl RequestObserver for RecordingObserver {
    fn on_request(&self, observation: &RequestObservation<'_>) {
        self.urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(observation.url.to_string());
    }

    fn on_response(&self, _observation: &ResponseObservation<'_>) {}
}

/// A standard, PNG request for the Berlin tile at zoom 12.
fn sample_request() -> RasterTileRequest {
    RasterTileRequest::new(
        2047,
        1361,
        12,
        RasterImageFormat::Png,
        RasterTileResolution::Standard,
    )
}

#[tokio::test]
async fn every_size_and_format_pair_requests_its_documented_path_and_query() {
    let server = MockServer::start().await;
    let fixture = fixture_bytes();
    let cases = [
        (
            RasterImageFormat::Png,
            RasterTileResolution::Standard,
            "256",
            "png",
        ),
        (
            RasterImageFormat::Png,
            RasterTileResolution::Retina,
            "512",
            "png",
        ),
        (
            RasterImageFormat::Jpeg,
            RasterTileResolution::Standard,
            "256",
            "jpeg",
        ),
        (
            RasterImageFormat::Jpeg,
            RasterTileResolution::Retina,
            "512",
            "jpeg",
        ),
    ];
    for (_image_format, _tile_resolution, size_segment, format_segment) in cases {
        Mock::given(method("GET"))
            .and(path(format!(
                "/v3/base/mc/12/2047/1361/{size_segment}/{format_segment}"
            )))
            .and(query_param(HERE_API_KEY_QUERY_PARAMETER, TEST_API_KEY))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(fixture.clone()))
            .expect(1)
            .mount(&server)
            .await;
    }

    let provider = provider_for(&server);
    for (image_format, tile_resolution, size_segment, format_segment) in cases {
        let request = RasterTileRequest::new(2047, 1361, 12, image_format, tile_resolution);
        let tile = provider
            .fetch_raster_tile(&request)
            .await
            .unwrap_or_else(|error| {
                panic!("the {size_segment}/{format_segment} tile must be fetched: {error:?}")
            });
        assert_eq!(tile.tile_x, 2047);
        assert_eq!(tile.tile_y, 1361);
        assert_eq!(tile.zoom_level, 12);
        assert_eq!(tile.image_format, image_format);
        assert_eq!(tile.tile_resolution, tile_resolution);
        assert_eq!(tile.image_bytes, fixture);
    }
    server.verify().await;
}

#[tokio::test]
async fn the_api_key_never_appears_in_an_observed_request_url() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/base/mc/12/2047/1361/256/png"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(fixture_bytes()))
        .expect(1)
        .mount(&server)
        .await;

    let observer = Arc::new(RecordingObserver::default());
    let provider = HereRasterTileProvider::with_base_url(
        client_with_observer(Arc::clone(&observer)),
        format!("{}/v3/base/mc", server.uri()),
    );
    provider
        .fetch_raster_tile(&sample_request())
        .await
        .expect("the recorded tile must replay");
    server.verify().await;

    let urls = observer.urls();
    assert_eq!(urls.len(), 1);
    assert!(
        !urls[0].contains(TEST_API_KEY),
        "the observed URL leaked the key: {}",
        urls[0]
    );
    assert!(
        urls[0].contains(&format!("{HERE_API_KEY_QUERY_PARAMETER}={REDACTED_VALUE}")),
        "the observed URL must show the redacted credential: {}",
        urls[0]
    );
}

#[tokio::test]
async fn an_authentication_failure_surfaces_the_status_without_the_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_string("invalid credential"))
        .expect(1)
        .mount(&server)
        .await;

    let error = provider_for(&server)
        .fetch_raster_tile(&sample_request())
        .await
        .expect_err("a rejected credential must surface");
    server.verify().await;
    match &error {
        EveryMapError::HttpError { status, .. } => assert_eq!(*status, 401),
        other => panic!("expected an HTTP error, got {other:?}"),
    }
    let displayed = error.to_string();
    let debugged = format!("{error:?}");
    assert!(!displayed.contains(TEST_API_KEY), "{displayed}");
    assert!(!debugged.contains(TEST_API_KEY), "{debugged}");
}

#[tokio::test]
async fn a_rate_limited_response_surfaces_the_provider_and_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "60")
                .set_body_string("slow down"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let error = provider_for(&server)
        .fetch_raster_tile(&sample_request())
        .await
        .expect_err("a rate limit must surface");
    server.verify().await;
    match error {
        EveryMapError::RateLimited {
            provider,
            retry_after_secs,
        } => {
            assert_eq!(provider, "here");
            assert_eq!(retry_after_secs, Some(60));
        }
        other => panic!("expected a rate-limit error, got {other:?}"),
    }
}

#[tokio::test]
async fn a_zoom_or_index_past_the_served_range_is_refused_before_any_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(fixture_bytes()))
        .expect(0)
        .mount(&server)
        .await;
    let provider = provider_for(&server);

    let too_deep = RasterTileRequest::new(
        0,
        0,
        HERE_RASTER_MAXIMUM_ZOOM_LEVEL + 1,
        RasterImageFormat::Png,
        RasterTileResolution::Standard,
    );
    assert!(matches!(
        provider.fetch_raster_tile(&too_deep).await,
        Err(EveryMapError::ValidationError(_))
    ));

    // At zoom 3 only 0..=7 indexes exist; 8 is out of range.
    for (tile_x, tile_y) in [(8, 1), (1, 8)] {
        let outside = RasterTileRequest::new(
            tile_x,
            tile_y,
            3,
            RasterImageFormat::Png,
            RasterTileResolution::Standard,
        );
        assert!(matches!(
            provider.fetch_raster_tile(&outside).await,
            Err(EveryMapError::ValidationError(_))
        ));
    }
    server.verify().await;
}

#[tokio::test]
async fn the_committed_fixture_replays_as_png_without_network() {
    let fixture = fixture_bytes();
    assert_eq!(
        &fixture[..PNG_SIGNATURE.len()],
        &PNG_SIGNATURE,
        "the committed fixture must be a PNG"
    );

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/base/mc/12/2047/1361/256/png"))
        .and(query_param(HERE_API_KEY_QUERY_PARAMETER, TEST_API_KEY))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(fixture.clone()))
        .expect(1)
        .mount(&server)
        .await;

    let tile = provider_for(&server)
        .fetch_raster_tile(&sample_request())
        .await
        .expect("the committed fixture must replay");
    server.verify().await;
    assert_eq!(tile.image_bytes, fixture);
}

#[test]
fn the_provider_descriptor_declares_the_raster_tiles_contract() {
    assert!(
        everymap_providers_here::PROVIDER_DESCRIPTOR.serves(ServedContract::RasterTiles),
        "HERE's descriptor must declare the raster tiles it now serves"
    );
    assert!(
        everymap_providers_here::PROVIDER_DESCRIPTOR.serves(ServedContract::VectorTiles),
        "the existing vector tiles contract stays declared"
    );
}
