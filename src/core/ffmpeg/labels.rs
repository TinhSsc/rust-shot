use super::Error;
use crate::i18n::{text, Language};

pub fn ffmpeg_error(e: crate::core::ffmpeg::Error, lang: Language) -> &'static str {
    use crate::core::ffmpeg::Error;
    let t = super::text(lang == Language::Vi);
    match e {
        Error::Network => t.ffmpeg_error_network,
        Error::Timeout => t.ffmpeg_error_timeout,
        Error::TooLarge => t.ffmpeg_error_too_large,
        Error::Io => t.ffmpeg_error_io,
        Error::Checksum => t.ffmpeg_error_checksum,
        Error::Archive => t.ffmpeg_error_archive,
        Error::Incompatible => t.ffmpeg_error_incompatible,
        Error::Missing => t.ffmpeg_error_missing,
        Error::Busy => t.ffmpeg_error_busy,
        Error::Cancelled => t.ffmpeg_error_network,
    }
}
