# Changelog

## [0.7.2](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.7.1...sxr-ledger-v0.7.2) (2026-12-23)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.3 to 0.7.4

## [0.7.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.7.0...sxr-ledger-v0.7.1) (2026-12-23)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.2 to 0.7.3

## [0.7.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.6.0...sxr-ledger-v0.7.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **deps:** patch URL and SQLite advisories ([#25](https://github.com/GodSpeedAI/RealityTrace/issues/25)) ([1151d0b](https://github.com/GodSpeedAI/RealityTrace/commit/1151d0b3361a0c839f23b4e5da705d633c64ac40))
* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.1 to 0.7.2

## [0.6.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.5.0...sxr-ledger-v0.6.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **deps:** patch URL and SQLite advisories ([#25](https://github.com/GodSpeedAI/RealityTrace/issues/25)) ([1151d0b](https://github.com/GodSpeedAI/RealityTrace/commit/1151d0b3361a0c839f23b4e5da705d633c64ac40))
* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.0 to 0.7.1

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.4.0...sxr-ledger-v0.5.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **deps:** patch URL and SQLite advisories ([#25](https://github.com/GodSpeedAI/RealityTrace/issues/25)) ([1151d0b](https://github.com/GodSpeedAI/RealityTrace/commit/1151d0b3361a0c839f23b4e5da705d633c64ac40))
* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.6.0 to 0.7.0

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.3.1...sxr-ledger-v0.4.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))


### Bug Fixes

* **deps:** patch URL and SQLite advisories ([#25](https://github.com/GodSpeedAI/RealityTrace/issues/25)) ([1151d0b](https://github.com/GodSpeedAI/RealityTrace/commit/1151d0b3361a0c839f23b4e5da705d633c64ac40))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.5.0 to 0.6.0

## [0.3.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.3.0...sxr-ledger-v0.3.1) (2026-11-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.4.0 to 0.5.0

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.2.1...sxr-ledger-v0.3.0) (2026-11-13)


### Features

* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.3.0 to 0.4.0

## [0.2.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.2.0...sxr-ledger-v0.2.1) (2026-09-25)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.2.0 to 0.3.0

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-ledger-v0.1.0...sxr-ledger-v0.2.0) (2026-09-25)


### Features

* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.1.0 to 0.2.0
