use super::check::{FETCH_TIMEOUT_MS, FETCH_TOTAL_TIMEOUT, MAX_FEED_BYTES};
use super::http;
use crate::core::update::{ChannelKind, UpdateError};
use std::{
    collections::HashMap,
    path::Path,
    sync::{mpsc::Sender, Mutex, OnceLock},
};
use velopack::{
    bundle::Manifest, download::download_url_to_file, sources::UpdateSource, Error, HttpOptions,
    VelopackAsset, VelopackAssetFeed,
};

const GITHUB_PREFIX: &str = "https://github.com/";

fn url_map() -> &'static Mutex<HashMap<String, String>> {
    static URLS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    URLS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) fn remember_feed_urls(feed: &PagesFeed) {
    let mut urls = url_map().lock().unwrap_or_else(|error| error.into_inner());
    for item in &feed.assets {
        if let Some(url) = &item.url {
            urls.insert(item.asset.FileName.clone(), url.clone());
        }
    }
}

pub(super) fn source_url_for(file_name: &str) -> Option<String> {
    url_map()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(file_name)
        .cloned()
}

pub struct PagesAsset {
    pub asset: VelopackAsset,
    pub url: Option<String>,
}

pub struct PagesFeed {
    pub assets: Vec<PagesAsset>,
    pub portable_url: Option<String>,
    pub release_url: Option<String>,
}

impl PagesFeed {
    pub fn latest_full(&self) -> Option<(&PagesAsset, semver::Version)> {
        let mut best: Option<(&PagesAsset, semver::Version)> = None;
        for item in &self.assets {
            if !item.asset.Type.eq_ignore_ascii_case("Full")
                || !item.asset.PackageId.eq_ignore_ascii_case("rust-shot")
            {
                continue;
            }
            let Ok(version) = semver::Version::parse(&item.asset.Version) else {
                continue;
            };
            if best.as_ref().is_none_or(|(_, current)| version > *current) {
                best = Some((item, version));
            }
        }
        best
    }
}

fn github_url(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .filter(|url| url.starts_with(GITHUB_PREFIX))
        .map(str::to_owned)
}

pub fn parse(bytes: &[u8]) -> Result<PagesFeed, UpdateError> {
    let root: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| UpdateError::InvalidFeed)?;
    let list = root
        .get("Assets")
        .or_else(|| root.get("assets"))
        .and_then(serde_json::Value::as_array)
        .filter(|items| !items.is_empty())
        .ok_or(UpdateError::InvalidFeed)?;
    let mut assets = Vec::with_capacity(list.len());
    for item in list {
        let asset: VelopackAsset =
            serde_json::from_value(item.clone()).map_err(|_| UpdateError::InvalidFeed)?;
        if asset.FileName.is_empty() || asset.Version.is_empty() || asset.PackageId.is_empty() {
            return Err(UpdateError::InvalidFeed);
        }
        let url = item
            .get("Url")
            .or_else(|| item.get("url"))
            .and_then(github_url);
        assets.push(PagesAsset { asset, url });
    }
    let portable_url = root
        .get("PortableUrl")
        .or_else(|| root.get("portableUrl"))
        .and_then(github_url);
    let release_url = root
        .get("ReleaseUrl")
        .or_else(|| root.get("releaseUrl"))
        .and_then(github_url);
    Ok(PagesFeed {
        assets,
        portable_url,
        release_url,
    })
}

pub fn fetch(channel: ChannelKind) -> Result<PagesFeed, UpdateError> {
    let url = format!("{}/releases.win.json", channel.velopack_base_url());
    let bytes = http::get(&url, MAX_FEED_BYTES, FETCH_TIMEOUT_MS, FETCH_TOTAL_TIMEOUT)?;
    parse(&bytes)
}

#[derive(Clone)]
pub struct PagesSource {
    base: String,
}

impl PagesSource {
    pub fn new(base: impl Into<String>) -> Self {
        Self { base: base.into() }
    }
}

impl UpdateSource for PagesSource {
    fn get_release_feed(
        &self,
        channel: &str,
        _app: &Manifest,
        _staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        let url = format!(
            "{}/releases.{}.json",
            self.base.trim_end_matches('/'),
            channel
        );
        let bytes = http::get(&url, MAX_FEED_BYTES, FETCH_TIMEOUT_MS, FETCH_TOTAL_TIMEOUT)
            .map_err(|error| Error::Other(error.code().to_owned()))?;
        let feed = parse(&bytes).map_err(|error| Error::Other(error.code().to_owned()))?;
        remember_feed_urls(&feed);
        Ok(VelopackAssetFeed {
            Assets: feed.assets.into_iter().map(|item| item.asset).collect(),
        })
    }

    fn download_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
        progress_sender: Option<Sender<i16>>,
    ) -> Result<(), Error> {
        let url = source_url_for(&asset.FileName)
            .ok_or_else(|| Error::Other("unsupported-url".into()))?;
        let options = HttpOptions {
            TimeoutMilliseconds: 120_000,
            ..Default::default()
        };
        download_url_to_file(&url, local_file, Some(&options), move |progress| {
            if let Some(tx) = &progress_sender {
                let _ = tx.send(progress);
            }
        })
    }
}
