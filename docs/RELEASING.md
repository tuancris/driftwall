# Releasing a new version

Installers are built by GitHub Actions, not on your machine and never committed.

1. Bump `version` in the root `Cargo.toml`.
2. Move the items under **Unreleased** in `CHANGELOG.md` to a new version heading.
3. Commit and tag:

   ```bash
   git commit -am "Release v0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

4. The **Release** workflow builds the `.dmg` (macOS universal) and the
   `setup.exe` + portable `.zip` (Windows), then creates a **draft** release.
5. Open the draft on GitHub (Releases), check the notes and files, then **Publish**.

You can also run the workflow by hand from the **Actions** tab ("Run workflow")
to test the build without tagging. The files then appear as downloadable
artifacts on the run page instead of a release.
