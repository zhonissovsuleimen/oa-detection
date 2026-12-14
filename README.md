# Knee osteoarthritis prediction from MRI masks

This project extracts measurements of the joint space and bone shape from femur and tibia MRI masks. The features were evaluated with support vector machines in Weka to classify the baseline Kellgren–Lawrence (KL) grade and predict knee osteoarthritis status two years later.

## Run the feature extractor

Use a recent stable Rust toolchain with Cargo. If you use Nix, run `nix develop` from the repository root to enter the development shell.

The extractor reads 160 masks per knee from `dataset/`. Each mask must be a 384 × 384, 8-bit grayscale PNG named `<case_id>_<slice_number>_pred.png`. Labels come from `dataset/knee_labels.csv`.

From the repository root, enter the extractor directory and run it.

```sh
cd feature-extraction
cargo run --release
```

This regenerates `baseline_kl_grade.arff` and `two_year_oa_status.arff` under `feature_exports/<feature_set>/`. Open these files in Weka for model training and evaluation. To export the compact subset, run `cargo run --release -- --compact`.
