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
   `setup.exe` + portable `.zip` (Windows), then publishes the release and marks
   it as **Latest**. No manual step is needed.
5. Check the release page on GitHub (Releases). If something is wrong, edit the
   notes there, or delete the release and tag, fix, and tag again.

You can also run the workflow by hand from the **Actions** tab ("Run workflow")
to test the build without tagging. The files then appear as downloadable
artifacts on the run page instead of a release.
