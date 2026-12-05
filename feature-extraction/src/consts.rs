pub const SLICES_PER_KNEE: usize = 160;
pub const MASK_WIDTH: u32 = 384;
pub const MASK_HEIGHT: u32 = 384;
pub(crate) const BRIGHT_MASK_PIXEL: u8 = 224;

pub const DATASET_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../dataset/");
