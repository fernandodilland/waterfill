# Contributing

Thank you for your interest in `waterfill`. Everyone who takes part follows the
[code of conduct](CODE_OF_CONDUCT.md).

## Where to start

- **Questions and ideas:** [Discussions](https://github.com/fernandodilland/waterfill/discussions).
- **Bugs and proposals:** [Issues](https://github.com/fernandodilland/waterfill/issues/new/choose).
- **Vulnerabilities:** privately, as [SECURITY.md](SECURITY.md) explains.

For anything larger than a fix, open an issue before writing the code, so that
nobody works in vain.

## Making a change

1. Fork the repository and create a branch from `main`.
2. Make the change, with a test that fails without it.
3. Note what users will see in `CHANGELOG.md`, under `Unreleased`.
4. Run the same checks as the CI:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --all-features
   cargo test --no-default-features
   ```

5. Open a pull request that explains the problem it solves.

## Guidelines

- Keep each pull request to a single topic.
- Avoid new dependencies. If one is needed, explain why.
- The project follows [Semantic Versioning](https://semver.org/). Breaking the
  public API requires a new major version.
- The minimum supported Rust version is 1.88. Raising it is a minor release.
- `README.md` is the reference. Translations in `docs/` follow it, and
  corrections by native speakers are very welcome.

Contributions are released under the [MIT license](LICENSE).
