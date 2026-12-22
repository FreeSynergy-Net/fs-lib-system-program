# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0

### English

- First version: start of a system program (absolute path only, fixed environment, bounded error text), start through `pkexec`, private file for hand-over. Moved from fs-os-rpm and fs-os-deb.
- Release (pre-V1 working version, only lightly tested, may change): the crate is published to the registry `freesynergy` (`publish = ["freesynergy"]`, `.cargo/config.toml`); the repo has the release callers (check, windows, release, `.fs/release.toml`) written by `fs-release repo-init`. The open cards of CHECKLIST.md (Windows private file, environment of the pkexec start, swap of the private file) stay open and are known limits of this version. No code change. Written with AI help (Claude Sonnet 5.5, controller C13).
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung: Start eines Systemprogramms (nur absoluter Pfad, feste Umgebung, begrenzter Fehlertext), Start über `pkexec`, private Datei zur Übergabe. Aus fs-os-rpm und fs-os-deb verschoben.
