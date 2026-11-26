use crate::{FeatureSet, Patient, ReadResult};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[rustfmt::skip]
const TARGETS: [(&str, &str, &[&str]); 2] = [
  ("V00XRKL", "baseline_kl_grade.arff", &["0", "1", "2", "3", "4"]),
  ("V03KL", "two_year_oa_status.arff", &["A", "B"]),
];

type Labels = [Option<&'static str>; 2];

pub struct Exporter {
  labels: HashMap<u32, Labels>,
  output_root: PathBuf,
}

impl Exporter {
  pub fn new(labels_csv: &Path, output_root: PathBuf) -> ReadResult<Self> {
    let mut reader = csv::ReaderBuilder::new()
      .trim(csv::Trim::All)
      .from_path(labels_csv)?;
    let headers = reader.headers()?;
    let column = |name: &str| {
      headers
        .iter()
        .position(|header| header == name)
        .ok_or_else(|| format!("Missing label CSV column {name}"))
    };
    let id_column = column("cases")?;
    let label_columns = [column(TARGETS[0].0)?, column(TARGETS[1].0)?];

    let mut labels = HashMap::new();
    for record in reader.records() {
      let record = record?;
      let id = record[id_column].parse::<u32>()?;
      let mut pair = [None; 2];
      for (i, &(target, _, allowed)) in TARGETS.iter().enumerate() {
        let value = &record[label_columns[i]];
        if !matches!(value, "" | "?") {
          pair[i] = Some(
            allowed
              .iter()
              .copied()
              .find(|&label| label == value)
              .ok_or_else(|| format!("Invalid {target} value {value:?} for case {id}"))?,
          );
        }
      }
      if labels
        .insert(id, pair)
        .is_some_and(|previous| previous != pair)
      {
        return Err(format!("Conflicting labels for case {id}").into());
      }
    }

    Ok(Self {
      labels,
      output_root,
    })
  }

  pub fn export(
    &self,
    patients: impl IntoIterator<Item = ReadResult<Patient>>,
    feature_sets: &[&dyn FeatureSet],
  ) -> ReadResult<()> {
    let mut seen = HashSet::new();
    let mut tables = Vec::new();
    for &set in feature_sets {
      let name = set.name();
      let path = Path::new(name);
      if !matches!(path.components().next(), Some(Component::Normal(part)) if part == path.as_os_str())
        || name.trim().is_empty()
        || name.chars().any(char::is_control)
        || !seen.insert(name)
      {
        return Err(format!("Invalid or duplicate feature set name {name:?}").into());
      }

      let mut columns = HashSet::new();
      let mut attributes = String::new();
      let names = set.feature_names();
      for column in &names {
        if column.trim().is_empty()
          || column.chars().any(char::is_control)
          || TARGETS.iter().any(|&(target, _, _)| target == column)
          || !columns.insert(column)
        {
          return Err(format!("Invalid or duplicate column {column:?} in {name}").into());
        }
        writeln!(attributes, "@attribute {} numeric", quote(column))?;
      }

      let tables_for_set = TARGETS.map(|(target, _, classes)| {
        let relation = quote(&format!("{name}_{target}"));
        format!(
          "@relation {relation}\n\n{attributes}@attribute {target} {{{}}}\n\n@data\n",
          classes.join(",")
        )
      });
      tables.push((names.len(), tables_for_set));
    }

    for patient in patients {
      let patient = patient?;
      let Some(labels) = self.labels.get(&patient.id) else {
        continue;
      };
      if labels.iter().all(Option::is_none) {
        continue;
      }
      for (&set, (column_count, outputs)) in feature_sets.iter().zip(&mut tables) {
        let values = set.extract(&patient.slices);
        if values.len() != *column_count {
          return Err(
            format!(
              "Expected {} values for {}, got {} for case {}",
              column_count,
              set.name(),
              values.len(),
              patient.id
            )
            .into(),
          );
        }

        let mut prefix = String::new();
        for value in values {
          match value {
            Some(value) if value.is_finite() => write!(prefix, "{value},")?,
            Some(_) => {
              return Err(
                format!("Non-finite value in {} for case {}", set.name(), patient.id).into(),
              );
            }
            None => prefix.push_str("?,"),
          }
        }
        for (label, output) in labels.iter().zip(outputs) {
          if let Some(label) = label {
            writeln!(output, "{prefix}{label}")?;
          }
        }
      }
    }

    for (&set, (_, outputs)) in feature_sets.iter().zip(tables) {
      let directory = self.output_root.join(set.name());
      fs::create_dir_all(&directory)?;
      for ((_, filename, _), contents) in TARGETS.iter().zip(outputs) {
        let path = directory.join(filename);
        fs::write(&path, contents)?;
        println!("Wrote {}", path.display());
      }
    }
    Ok(())
  }
}

fn quote(name: &str) -> String {
  format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'"))
}
