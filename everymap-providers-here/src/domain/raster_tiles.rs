//! Raster tiles from the HERE Raster Tile API v3.
//!
//! The provider implements [`RasterTileProvider`] against the documented
//! rendered-tile path `{z}/{x}/{y}/{size}/{format}` under the API's
//! map-content base. The request's resolution selects the `256` or `512`
//! size segment, and its image format selects `png` or `jpeg`. Every
//! returned [`RasterTileData`] echoes the request's format and resolution, so
//! a cache key or renderer never has to re-derive what the bytes are.

use crate::client::HereClient;
use async_trait::async_trait;
use everymap_core::domains::tiling::{
    RasterImageFormat, RasterTileData, RasterTileProvider, RasterTileRequest, RasterTileResolution,
};
use everymap_core::error::{EveryMapError, EveryMapResult};
use everymap_core::http::Method;
use std::sync::Arc;

/// Base address of the HERE Raster Tile API v3 map-content tiles.
const RASTER_TILE_BASE_URL: &str = "https://maps.hereapi.com/v3/base/mc";

/// Size path segment of the standard-resolution request.
const STANDARD_TILE_SIZE_PATH_SEGMENT: &str = "256";

/// Size path segment of the retina-resolution request: twice the texels per
/// edge for the same logical tile span.
const RETINA_TILE_SIZE_PATH_SEGMENT: &str = "512";

/// Deepest zoom level the Raster Tile API serves.
pub const HERE_RASTER_MAXIMUM_ZOOM_LEVEL: u8 = 20;

/// Raster tiles served from the HERE Raster Tile API v3.
///
/// Construct one with [`Self::new`] for the public HERE host, or
/// [`Self::with_base_url`] to point the provider at another service root.
pub struct HereRasterTileProvider {
    pub(crate) client: Arc<HereClient>,
    pub(crate) base_url: String,
}

impl HereRasterTileProvider {
    /// Builds a tile provider against the public HERE host.
    ///
    /// # Parameters
    /// - `client` — the client every request goes through; it applies the
    ///   `apiKey` credential.
    ///
    /// # Returns
    /// A provider serving the Raster Tile API's map-content base tiles.
    pub fn new(client: Arc<HereClient>) -> Self {
        Self {
            client,
            base_url: RASTER_TILE_BASE_URL.to_string(),
        }
    }

    /// Builds a tile provider against an explicit map-content base address.
    ///
    /// # Parameters
    /// - `client` — the client every request goes through.
    /// - `base_url` — the base the `{z}/{x}/{y}/{size}/{format}` path is
    ///   appended to.
    ///
    /// # Returns
    /// A provider serving tiles under `base_url`.
    pub fn with_base_url(client: Arc<HereClient>, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl RasterTileProvider for HereRasterTileProvider {
    /// Fetches one web-mercator XYZ raster tile.
    ///
    /// # Parameters
    /// - `request` — tile coordinates, image format and resolution.
    ///
    /// # Returns
    /// The encoded tile bytes together with the request's format and
    /// resolution.
    ///
    /// # Errors
    /// Returns [`EveryMapError::ValidationError`] when the zoom level exceeds
    /// the service maximum or a tile index is outside the zoom level's range,
    /// and the shared client's HTTP, rate-limit or transport error when the
    /// tile cannot be fetched.
    async fn fetch_raster_tile(
        &self,
        request: &RasterTileRequest,
    ) -> EveryMapResult<RasterTileData> {
        if request.zoom_level > HERE_RASTER_MAXIMUM_ZOOM_LEVEL {
            return Err(EveryMapError::ValidationError(format!(
                "zoom level {} exceeds the documented Raster Tile API maximum of \
                 {HERE_RASTER_MAXIMUM_ZOOM_LEVEL}",
                request.zoom_level
            )));
        }
        let maximum_tile_index = (1_u32 << request.zoom_level) - 1;
        if request.tile_x > maximum_tile_index || request.tile_y > maximum_tile_index {
            return Err(EveryMapError::ValidationError(format!(
                "tile x={} y={} exceeds the {maximum_tile_index} maximum at zoom {}",
                request.tile_x, request.tile_y, request.zoom_level
            )));
        }
        let url = format!(
            "{}/{}/{}/{}/{}/{}",
            self.base_url,
            request.zoom_level,
            request.tile_x,
            request.tile_y,
            tile_size_path_segment(request.tile_resolution),
            image_format_path_segment(request.image_format),
        );
        let http_request = self.client.build_request(Method::GET, &url);
        let response = self.client.request(http_request).await?;
        Ok(RasterTileData::for_request(request, response.into_body()))
    }
}

/// Size path segment the Raster Tile API expects for a resolution.
fn tile_size_path_segment(tile_resolution: RasterTileResolution) -> &'static str {
    match tile_resolution {
        RasterTileResolution::Standard => STANDARD_TILE_SIZE_PATH_SEGMENT,
        RasterTileResolution::Retina => RETINA_TILE_SIZE_PATH_SEGMENT,
    }
}

/// Format path segment the Raster Tile API expects for an image format.
fn image_format_path_segment(image_format: RasterImageFormat) -> &'static str {
    match image_format {
        RasterImageFormat::Png => "png",
        RasterImageFormat::Jpeg => "jpeg",
    }
}

#[cfg(test)]
mod tests {
    use super::{image_format_path_segment, tile_size_path_segment};
    use everymap_core::domains::tiling::{RasterImageFormat, RasterTileResolution};

    #[test]
    fn image_formats_map_to_the_documented_path_segments() {
        assert_eq!(image_format_path_segment(RasterImageFormat::Png), "png");
        assert_eq!(image_format_path_segment(RasterImageFormat::Jpeg), "jpeg");
    }

    #[test]
    fn resolutions_map_to_the_documented_size_segments() {
        assert_eq!(
            tile_size_path_segment(RasterTileResolution::Standard),
            "256"
        );
        assert_eq!(tile_size_path_segment(RasterTileResolution::Retina), "512");
    }
}
