# Security Policy

## Supported Versions

Security fixes are provided for the latest release of `zgndia/zefork`.

| Version        | Supported |
| -------------- | --------- |
| Latest release | Yes       |
| Older releases | No        |

## Reporting a Vulnerability

Please do **not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately through GitHub Security Advisories:

- https://github.com/zgndia/zefork/security/advisories/new

Include reproduction steps, affected version, and impact if known.

## Scope

- **Fork-specific code** (native Windows CPU/GPU polling, floating island starter bar, GlazeFork urgency indicator, release packaging): report in this repository.
- **Inherited upstream code**: vulnerabilities originating in upstream [`glzr-io/zebar`](https://github.com/glzr-io/zebar) should also be reported upstream.

## Verifying Releases

Release installers are currently unsigned. Always verify downloads against:

1. The `SHA256SUMS.txt` file attached to the release.
2. GitHub build provenance attestations (`gh attestation verify <file> --repo zgndia/zefork`).
