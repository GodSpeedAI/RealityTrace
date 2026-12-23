# Changelog

## [0.9.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.8.0...sxr-verify-v0.9.0) (2026-12-23)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.3 to 0.7.4

## [0.8.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.7.0...sxr-verify-v0.8.0) (2026-12-23)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.2 to 0.7.3

## [0.7.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.6.0...sxr-verify-v0.7.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.1 to 0.7.2

## [0.6.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.5.0...sxr-verify-v0.6.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.0 to 0.7.1

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.4.0...sxr-verify-v0.5.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.6.0 to 0.7.0

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.3.1...sxr-verify-v0.4.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.5.0 to 0.6.0

## [0.3.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.3.0...sxr-verify-v0.3.1) (2026-11-15)

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.2.1...sxr-verify-v0.3.0) (2026-11-13)


### Features

* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))


### Bug Fixes

* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))

## [0.2.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.2.0...sxr-verify-v0.2.1) (2026-09-25)

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-verify-v0.1.0...sxr-verify-v0.2.0) (2026-09-25)


### Features

* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))
