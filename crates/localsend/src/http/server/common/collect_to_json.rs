use crate::http::server::common::error::AppError;
use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use hyper::StatusCode;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tokio::sync::Semaphore;

/// MyShelf: who a device is. A few hundred bytes in real life.
pub(crate) const LARGEST_GREETING: usize = 64 * 1024;
/// MyShelf: a list of files with small pictures of their covers.
pub(crate) const LARGEST_LIST: usize = 8 * 1024 * 1024;
/// MyShelf: so many are read at the same time, and each has so long. Anybody in the network can ask.
static READING: Semaphore = Semaphore::const_new(8);
const LONGEST: Duration = Duration::from_secs(20);

pub(crate) trait CollectToJson {
    async fn collect_to_json<T: DeserializeOwned>(self, largest: usize) -> Result<T, AppError>;
}

impl CollectToJson for Incoming {
    async fn collect_to_json<T: DeserializeOwned>(self, largest: usize) -> Result<T, AppError> {
        let _place = READING
            .try_acquire()
            .map_err(|_| AppError::Status(StatusCode::SERVICE_UNAVAILABLE))?;
        let bytes = tokio::time::timeout(LONGEST, Limited::new(self, largest).collect())
            .await
            .map_err(|_| AppError::Status(StatusCode::REQUEST_TIMEOUT))?
            .map_err(|_| AppError::Status(StatusCode::PAYLOAD_TOO_LARGE))?
            .to_bytes();
        serde_json::from_slice::<T>(&bytes).map_err(|err| {
            tracing::warn!("Failed to parse JSON body: {err:#}");
            AppError::BadRequest("Invalid JSON body".to_string())
        })
    }
}
