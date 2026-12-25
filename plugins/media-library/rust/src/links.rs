use halogen::form::FileVisibility;
use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::container::Inject;
use laravel::routing::Params;
use laravel::storage::FileResponse;
use laravel::time::ToSpan;
use spatie_medialibrary::{Error, Media, MediaLibrary};

/// The plugin's route of a private file whose disk signs no URL, the original's without a conversion.
pub(crate) const FILE_ROUTE: &str = "/media-library/files/{media}/{conversion?}";

/// How long a private file's link works, as a private `FileUpload`'s does.
const LINK_LIFETIME_MINUTES: i64 = 30;

/// How the browser reaches a file of a disk.
enum Delivery {
    /// The disk's permanent URL.
    Public,
    /// The disk's own URL that expires: S3's, or a local disk's under its mount.
    Signed,
    /// The plugin's route, signed with the application's key, which streams the file from a disk that signs none.
    Routed,
}

/// The URLs that a page shows for media: a public collection's, and a private one's for thirty minutes.
pub(crate) struct Links<'a> {
    library: &'a MediaLibrary,
    visibility: Option<FileVisibility>,
}

impl<'a> Links<'a> {
    pub(crate) fn new(library: &'a MediaLibrary, visibility: Option<FileVisibility>) -> Self {
        Self { library, visibility }
    }

    /// What previews `media`: the conversion `preview` once it exists, else the original for an image that the
    /// browser draws, else nothing. A conversion that isn't generated yet has no file to answer with.
    pub(crate) async fn preview(&self, media: &Media, preview: Option<&str>) -> laravel::Result<Option<String>> {
        match preview {
            Some(conversion) if media.has_generated_conversion(conversion) => {
                Ok(Some(self.url(media, conversion).await?))
            }
            _ => self.original(media).await,
        }
    }

    /// The original of an image that the browser draws, which the image editor crops.
    pub(crate) async fn original(&self, media: &Media) -> laravel::Result<Option<String>> {
        if is_drawable(&media.mime_type) {
            Ok(Some(self.url(media, "").await?))
        } else {
            Ok(None)
        }
    }

    async fn url(&self, media: &Media, conversion: &str) -> laravel::Result<String> {
        let (disk, _) = self.library.get_path(media, conversion)?;
        let filesystems = &laravel::config().filesystems;
        match delivery(filesystems, disk, self.visibility) {
            Delivery::Public => Ok(self.library.get_url(media, conversion).await?),
            Delivery::Signed => {
                let expires = laravel::now()
                    .timestamp()
                    .checked_add(LINK_LIFETIME_MINUTES.minutes())?;
                let expires = u64::try_from(expires.as_second())?;
                Ok(self.library.get_temporary_url(media, conversion, expires).await?)
            }
            Delivery::Routed => {
                let mut parameters = vec![("media", media.id.to_string())];
                if !conversion.is_empty() {
                    parameters.push(("conversion", conversion.to_owned()));
                }
                laravel::url::temporary_signed_route(serve, LINK_LIFETIME_MINUTES.minutes(), parameters)
            }
        }
    }
}

fn delivery(filesystems: &Filesystems, disk: &str, visibility: Option<FileVisibility>) -> Delivery {
    let public = match visibility {
        Some(visibility) => visibility == FileVisibility::Public,
        None => disk == "public",
    };
    if public {
        Delivery::Public
    } else if signs(filesystems, disk) {
        Delivery::Signed
    } else {
        Delivery::Routed
    }
}

fn signs(filesystems: &Filesystems, disk: &str) -> bool {
    match filesystems.disks.get(disk) {
        Some(DiskConfig::Local(local)) => local.mount.is_some(),
        Some(DiskConfig::S3(_) | DiskConfig::LaravelCloud(_)) => true,
        Some(DiskConfig::ReadThrough(disks)) => signs(filesystems, &disks.primary),
        None => false,
    }
}

/// Whether a browser draws an image of `mime_type` in an `img`. SVG is left out, since the plugin's route would serve
/// it from the application's origin.
pub(crate) fn is_drawable(mime_type: &str) -> bool {
    matches!(
        mime_type,
        "image/jpeg" | "image/png" | "image/gif" | "image/webp" | "image/avif" | "image/bmp"
    )
}

/// `GET /media-library/files/{media}/{conversion?}`, behind a signature that only a page of a reader who may see the
/// media hands out: a private media's conversion once it exists, or its original when the browser draws it.
pub(crate) async fn serve(
    Params((media, conversion)): Params<(i64, Option<String>)>,
    library: Inject<MediaLibrary>,
) -> laravel::Result<FileResponse> {
    let media = match library.find(media).await {
        Err(Error::NotFound(_)) => return Err(laravel::abort(404)),
        found => found?,
    };
    let conversion = conversion.unwrap_or_default();
    let served = if conversion.is_empty() {
        is_drawable(&media.mime_type)
    } else {
        media.has_generated_conversion(&conversion)
    };
    if !served {
        return Err(laravel::abort(404));
    }
    Ok(library.response(&media, &conversion, true)?)
}

#[cfg(test)]
mod tests {
    use laravel::config::filesystems::{LocalDisk, ReadThroughDisk};

    use super::*;

    fn filesystems() -> Filesystems {
        let mut filesystems = Filesystems::default();
        filesystems
            .add_disk("public", LocalDisk::new("public").mount("/storage").public())
            .add_disk("mounted", LocalDisk::new("mounted").mount("/files"))
            .add_disk("private", LocalDisk::new("private"))
            .add_disk("through", ReadThroughDisk::new("private", "mounted"));
        filesystems
    }

    #[test]
    fn a_private_file_is_signed_where_its_disk_signs_and_routed_where_it_doesnt() {
        let filesystems = filesystems();
        assert!(matches!(delivery(&filesystems, "public", None), Delivery::Public));
        assert!(matches!(delivery(&filesystems, "mounted", None), Delivery::Signed));
        assert!(matches!(delivery(&filesystems, "private", None), Delivery::Routed));
        assert!(matches!(delivery(&filesystems, "through", None), Delivery::Routed));
        assert!(matches!(
            delivery(&filesystems, "public", Some(FileVisibility::Private)),
            Delivery::Signed
        ));
        assert!(matches!(
            delivery(&filesystems, "private", Some(FileVisibility::Public)),
            Delivery::Public
        ));
    }
}
