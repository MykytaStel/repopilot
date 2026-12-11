# RP30-12 CI and dependency contracts

## Scope

This slice adds two ordinary-review integrity signals:

- `integrity.required-check-removed` separates removed test, lint, and type
  check jobs, steps, and npm scripts from other gate relaxations. A renamed
  workflow step with the same recognized check kind remains a safe control.
- `integrity.dependency-lock-mismatch` detects a newly inconsistent pair of
  `package.json` and npm v2/v3 `package-lock.json` root dependency metadata.
  It checks dependencies, devDependencies, optionalDependencies, and
  peerDependencies. It emits only when the pair agreed before the change and
  disagrees after, avoiding inherited inconsistency.

A format-only lockfile edit does not change root declarations. Coordinated
manifest and lockfile edits that keep the root declarations equal are safe
controls.

## Deliberate limits

The lock consistency pilot handles sibling `package.json` and
`package-lock.json` files with supported string dependency specs and lockfile
version 2 or 3. It does not interpret npm shrinkwrap, v1 lockfiles, package
manager migrations, workspace protocol semantics across roots, malformed files,
or non-string dependency declarations. Unknown input fails closed.

The required-check detector uses the existing bounded check-name and command
recognizers. It does not resolve branch protection, reusable workflow calls,
external CI providers, or whether a repository's check is marked required on
the hosting service.

## Evidence

The precision fixture has one positive for a newly mismatched manifest/lock
pair and two quiet controls: a format-only lockfile edit and a coordinated
root-spec update. The workflow fixture has one removed-check positive and a
quiet same-kind command rewrite. These are selected regression probes, not
precision estimates.

An offline native npm smoke used Node 26.13.1 / npm 11.20.0 and a local `file:`
dependency: `npm ci` rejected the manifest-only update with the explicit
package/lock synchronization error; it passed after a cosmetic lockfile JSON
rewrite and after regenerating the lockfile for a coordinated manifest update.
The v0.30 evidence ledger records these results alongside Rust verification.
