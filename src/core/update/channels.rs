use serde::Deserialize;

#[derive(Deserialize)]
struct ChannelsConfig {
    beta: ChannelDef,
    tag: ChannelDef,
}

#[derive(Deserialize)]
struct ChannelDef {
    package_name: String,
    publisher: String,
    architecture: String,
    feed_url: String,
    velopack_base_url: String,
}

fn config() -> &'static ChannelsConfig {
    static CONFIG: std::sync::OnceLock<ChannelsConfig> = std::sync::OnceLock::new();
    CONFIG.get_or_init(|| {
        serde_json::from_str(include_str!("../../../packaging/channels.json"))
            .expect("embedded channels.json is valid")
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    Beta,
    Tag,
}

impl ChannelKind {
    pub fn package_name(self) -> &'static str {
        match self {
            Self::Beta => &config().beta.package_name,
            Self::Tag => &config().tag.package_name,
        }
    }

    pub fn publisher(self) -> &'static str {
        match self {
            Self::Beta => &config().beta.publisher,
            Self::Tag => &config().tag.publisher,
        }
    }

    pub fn architecture(self) -> &'static str {
        match self {
            Self::Beta => &config().beta.architecture,
            Self::Tag => &config().tag.architecture,
        }
    }

    pub fn feed_url(self) -> &'static str {
        match self {
            Self::Beta => &config().beta.feed_url,
            Self::Tag => &config().tag.feed_url,
        }
    }

    pub fn velopack_base_url(self) -> &'static str {
        match self {
            Self::Beta => &config().beta.velopack_base_url,
            Self::Tag => &config().tag.velopack_base_url,
        }
    }
}

pub fn channel_for_package(name: &str) -> Option<ChannelKind> {
    if name == config().beta.package_name {
        Some(ChannelKind::Beta)
    } else if name == config().tag.package_name {
        Some(ChannelKind::Tag)
    } else {
        None
    }
}
