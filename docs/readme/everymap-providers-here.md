# everymap-providers-here

[HERE Technologies](https://www.here.com) provider for [EveryMap-RS](https://github.com/angoratek/everymap-rs) — the most complete implementation, serving eleven of the sixteen contracts.

## Contracts

| Contract | Trait | Implementation |
|---|---|---|
| Geocoding | `Geocoder` | `HereGeocoder` |
| Routing | `Router` | `HereRouter` ¹ |
| Traffic | `TrafficProvider` | `HereTraffic` |
| Raster tiles | `RasterTileProvider` | `HereRasterTileProvider` |
| Vector tiles | `VectorTileProvider` | `HereTileProvider` |
| Isoline | `IsolineProvider` | `HereIsoline` |
| Matching | `RouteMatcher` | `HereRouteMatcher` |
| Tour | `TourPlanner` | `HereTourPlanner` |
| Positioning | `NetworkPositioner` | `HerePositioner` |
| Attributes | `AttributeProvider` | `HereAttributeProvider` |
| Imaging | `MapImageProvider` | `HereMapImageProvider` |

Not served: place search, type-ahead, distance matrix, elevation and offline routing. Those calls return `EveryMapError::UnsupportedDomain`.

¹ Routes two endpoints. A request with more waypoints is refused with `EveryMapError::UnsupportedDomain` rather than silently dropping the stops.

## Installation

```bash
cargo add everymap-providers-here everymap-core
```

## Quick start

```rust
use everymap_core::auth::ApiKeyProvider;
use everymap_core::domains::search::{Geocoder, GeocodeOptions};
use everymap_providers_here::client::HereClient;
use everymap_providers_here::domain::search::HereGeocoder;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // HERE authenticates via the `apiKey` query parameter.
    let auth = Arc::new(ApiKeyProvider::new("YOUR_API_KEY".to_string(), "apiKey".to_string()));
    let client = Arc::new(HereClient::new(auth));

    let geocoder = HereGeocoder::new(client);
    let result = geocoder.geocode("Berlin", &GeocodeOptions::default()).await.unwrap();

    for item in &result.items {
        println!("{}: ({}, {})", item.title.as_deref().unwrap_or("?"),
            item.coordinate.lat, item.coordinate.lng);
    }
}
```

## Provider-specific features

Every contract HERE serves has an implementation, and each domain module carries HERE-specific rich types (e.g. `HereRouteOptions` with EV, fuel, truck, and driver parameters; `HereMatchedRoute` for Route Matching v8 with compound `fastest;car;traffic:disabled` modes). Each domain derives its endpoint from one configurable service root (`with_base_url`), defaulting to HERE's public host for that API.

Extension traits expose HERE-only capabilities beyond the core traits: `HereGeocoderExt` (rich Search API discovery, e.g. `discover()`), `HereTrafficExt`, `HerePositionerExt`, `HereTourPlannerExt`, and `HereAttributeExt`.

HERE serves MVT vector tiles through `VectorTileProvider`, requesting the Vector Tile API's `omv` output between zoom 0 and 17; another layer is one call away through `fetch_vector_tile_in_layer`. See the [root README](https://github.com/angoratek/everymap-rs#cli-usage) for the Berlin z14 example coordinates.

HERE serves raster imagery through `RasterTileProvider`, requesting the Raster Tile API's `{z}/{x}/{y}/{size}/{format}` tiles between zoom 0 and 20. `Standard` resolution selects the 256-pixel tile and `Retina` the 512-pixel tile; `Png` and `Jpeg` select the matching encoding, and every returned tile echoes the requested format and resolution.