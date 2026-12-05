use crate::consts::{DATASET_PATH, MASK_HEIGHT, MASK_WIDTH, SLICES_PER_KNEE};
use image::{DynamicImage, GrayImage};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub mod consts;
pub mod exporter;
pub mod features;

pub struct Slice {
  pub number: u32,
  pub image: GrayImage,
}

pub struct Patient {
  pub id: u32,
  pub slices: Vec<Slice>,
}

pub trait FeatureSet {
  fn name(&self) -> &str;

  fn feature_names(&self) -> Vec<String>;

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>>;
}

type ReadResult<T> = Result<T, Box<dyn std::error::Error>>;

pub fn read_dataset() -> ReadResult<impl Iterator<Item = ReadResult<Patient>>> {
  let mut patients: BTreeMap<u32, Vec<(u32, PathBuf)>> = BTreeMap::new();

  for entry in fs::read_dir(DATASET_PATH)? {
    let path = entry?.path();
    let filename = path
      .file_name()
      .and_then(|name| name.to_str())
      .ok_or("Invalid filename")?;
    let Some(stem) = filename.strip_suffix("_pred.png") else {
      continue;
    };
    let (id, number) = stem.split_once('_').ok_or("Invalid slice filename")?;
    let id: u32 = id.parse()?;
    let number: u32 = number.parse()?;
    patients.entry(id).or_default().push((number, path));
  }

  let knees = patients
    .into_iter()
    .map(|(id, mut paths)| -> ReadResult<Patient> {
      let slice_count = paths.len();
      if slice_count != SLICES_PER_KNEE {
        return Err(
          format!("Knee {id} has {slice_count} slices, expected {SLICES_PER_KNEE}").into(),
        );
      }
      paths.sort_by_key(|(number, _)| *number);
      let mut slices = Vec::with_capacity(SLICES_PER_KNEE);
      for (number, path) in paths {
        let DynamicImage::ImageLuma8(image) = image::open(&path)? else {
          return Err(format!("Mask {} must be 8-bit grayscale", path.display()).into());
        };
        let (width, height) = image.dimensions();
        if (width, height) != (MASK_WIDTH, MASK_HEIGHT) {
          return Err(
            format!(
              "Mask {} is {width}x{height}, expected {MASK_WIDTH}x{MASK_HEIGHT}",
              path.display()
            )
            .into(),
          );
        }
        slices.push(Slice { number, image });
      }
      Ok(Patient { id, slices })
    });
  Ok(knees)
}
