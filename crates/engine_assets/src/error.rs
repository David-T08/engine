pub type AssetResult<T> = Result<T, AssetError>;

#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("failed to load asset: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid mesh data: {0}")]
    Mesh(#[from] tobj::LoadError),

    #[error("invalid image data: {0}")]
    Image(#[from] image::ImageError),
}
