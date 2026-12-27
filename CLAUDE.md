# Glove Code

- The editor of Glove OS in its own repository (it left `glove/crates/code` with its history at 1.0.0).
- glove-ui is the submodule `ui` (default branch `main`); a change to the kit goes there first.
- Texts in the code in Portuguese, translated in `locales/en.po`.
- Visual tests only in the hidden session of the Glove repository (`../glove/target/hidden-session`).
- Release: bump `version` in Cargo.toml, tag `vX.Y.Z`; CI publishes the .deb on the release, and Glove OS
  takes it into its apt by `glove_code_version` in its `glove-setup-tool.sh`.
