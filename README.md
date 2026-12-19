# DTLC — Device Trust Login Check

**An open-source, language-agnostic device trust verification solution.**

DTLC is a reusable solution designed to help applications identify and verify trusted devices across sessions.

It focuses exclusively on device trust, leaving user identity, account authentication, and authorization entirely under the responsibility of the integrating application.

## Core Principles

- **Language-Agnostic:** Designed to be implemented and integrated across different programming languages.
- **Developer-Controlled:** Developers retain control over their infrastructure and device trust policies.
- **Privacy-Oriented:** DTLC verifies device trust, not user identity.
- **Reusable:** Designed to be integrated into existing applications rather than replacing their authentication systems.

## Architecture

DTLC consists of two main concepts:

### DTLC — Device Trust Login Check

The device trust verification mechanism responsible for determining whether a device can be recognized as trusted by an application.

### DCEK — Device Check Encrypted Key

The encrypted key mechanism associated with device trust persistence.

Each integrating application is responsible for providing and managing its own infrastructure and persistent storage.

## Security

DTLC uses SHA-256 as its hashing standard.

Hashing alone does not establish device authenticity. Implementations must also consider secure key management, integrity verification, and protection against device impersonation.

## Authentication

DTLC does not authenticate users.

Account authentication, identity verification, and authorization must be implemented independently by the application integrating DTLC.

## License

This project is licensed under the Apache License 2.0.

See the [LICENSE](LICENSE) file for details.

## Status

DTLC is under development.

Features, APIs, and implementation details may change as the project evolves.

---

**DTLC — Device trust, under developer control.**
