use image::GrayImage;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub mod exporter;
pub mod features;

const DATASET_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../dataset/");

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

  fn feature_names(&self) -> &[&str];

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

  Ok(patients.into_iter().map(|(id, mut paths)| {
    paths.sort_by_key(|(number, _)| *number);
    let slices = paths
      .into_iter()
      .map(|(number, path)| {
        let image = image::open(path)?.into_luma8();
        Ok(Slice { number, image })
      })
      .collect::<Result<_, image::ImageError>>()?;
    Ok(Patient { id, slices })
  }))
}
