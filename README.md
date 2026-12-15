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

This regenerates `baseline_kl_grade.arff` and `two_year_oa_status.arff` under `feature_exports/<feature_set>/`. 


## Run the models in Weka Explorer

1. Open Weka and select Explorer.
2. In Preprocess, click Open file and select the corresponding .arff file.
3. Go to Classify. Click Choose, expand functions, and select SMO.
4. Under Test options, select Cross-validation and set Folds to 10. In the class dropdown below Test options, select V00XRKL.
5. Click Start. In Classifier output, scroll to Detailed Accuracy By Class for precision, recall, and F-measure (F1), and Confusion Matrix.
