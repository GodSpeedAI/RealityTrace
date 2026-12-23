# Changelog

## [0.5.3](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.5.2...sxr-git-v0.5.3) (2026-12-23)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.3 to 0.7.4

## [0.5.2](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.5.1...sxr-git-v0.5.2) (2026-12-23)


### Bug Fixes

* **cli:** enrolling a repository again returns its enrollment ([#37](https://github.com/GodSpeedAI/RealityTrace/issues/37)) ([892847e](https://github.com/GodSpeedAI/RealityTrace/commit/892847e9bcf05e50cba8b04e379b4245ab1fd0d2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.2 to 0.7.3

## [0.5.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.5.0...sxr-git-v0.5.1) (2026-12-22)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.1 to 0.7.2

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.4.0...sxr-git-v0.5.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.0 to 0.7.1

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.3.0...sxr-git-v0.4.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.6.0 to 0.7.0

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.2.3...sxr-git-v0.3.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.5.0 to 0.6.0

## [0.2.3](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.2.2...sxr-git-v0.2.3) (2026-11-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.4.0 to 0.5.0

## [0.2.2](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.2.1...sxr-git-v0.2.2) (2026-11-13)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.3.0 to 0.4.0

## [0.2.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.2.0...sxr-git-v0.2.1) (2026-09-25)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.2.0 to 0.3.0

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-git-v0.1.0...sxr-git-v0.2.0) (2026-09-25)


### Features

* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.1.0 to 0.2.0
