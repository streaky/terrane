# Submit Terrane dependencies to GitHub

This Action reports the exact crates.io versions in every regular, tracked `terrane-dependencies.lock` at the triggering commit, including nested projects. It needs Git and Python 3.11+ (`ubuntu-latest` has both), not Cargo, Terrane, or a registry token. It doesn't rename, generate, or modify any files.

Enable the dependency graph and Dependabot alerts in the consuming repository's security settings. Once the Action is published, add this workflow to that repository, substituting the full commit SHA of the Terrane revision containing the Action. Change `main` if your default branch has a different name.

```yaml
name: Terrane dependency graph
on:
  push:
    branches: [main]
permissions: {}
jobs:
  submit:
    runs-on: ubuntu-latest
    permissions:
      contents: write
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: streaky/terrane/.github/actions/submit-dependencies@FULL_COMMIT_SHA
```

Run on trusted default-branch commits, not untrusted pull requests: GitHub's [dependency submission endpoint](https://docs.github.com/en/rest/dependency-graph/dependency-submission#create-a-snapshot-of-dependencies-for-a-repository) requires `contents: write`. No separate secret is needed. The caller must have access to the Action repository. After a successful run, check **Insights → Dependency graph** for the lockfile path and `terrane-lockfiles` detector.

Each lockfile is a separate manifest in a single snapshot. The synthetic projection root determines direct versus indirect relationships when present; there is no claim about runtime versus test scope. Local/path, Git, and alternate-registry packages are not represented as crates.io releases. Any crates.io packages they pull in are still reported. The Action sends an empty manifest set if the last lockfile is removed so the previous inventory can be superseded. A malformed lockfile fails the run rather than submitting a partial inventory.

This enables advisory matching for submitted Cargo packages. It does **not** teach Dependabot to edit Terrane manifests or open version-update PRs. The [Terrane repository's own workflow](../../workflows/terrane-dependencies.yml) uses the Action directly from its checkout.
