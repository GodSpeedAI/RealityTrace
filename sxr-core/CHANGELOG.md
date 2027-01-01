# Changelog

## [0.8.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.7.3...sxr-core-v0.8.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* **settlement:** mixed evidence is partially_settled, debt requires a settled outcome, and unknown threshold kinds are refused.

### Bug Fixes

* **settlement:** apply the declared threshold and never settle over a contradiction ([#40](https://github.com/GodSpeedAI/RealityTrace/issues/40)) ([4209c9d](https://github.com/GodSpeedAI/RealityTrace/commit/4209c9d4a81a97a812d9eaec98f33ce2b6edef23))

## [0.7.3](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.7.2...sxr-core-v0.7.3) (2026-12-23)

## [0.7.2](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.7.1...sxr-core-v0.7.2) (2026-12-22)

## [0.7.1](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.7.0...sxr-core-v0.7.1) (2026-12-18)

## [0.7.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.6.0...sxr-core-v0.7.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **contracts:** comparison profile, observed representation and residual v1 (WP-11) ([635b876](https://github.com/GodSpeedAI/RealityTrace/commit/635b8769dac6a77a87c84f4a7206e5fe06e584f1))
* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **evidence:** bind a frozen security-acceptance producer and name field-level differences ([8c95489](https://github.com/GodSpeedAI/RealityTrace/commit/8c9548990bd21f091e790a7d16c4eedf37f54a64))
* **evidence:** carry the exact context bundle identity into E8 ([0e2a97b](https://github.com/GodSpeedAI/RealityTrace/commit/0e2a97b4347c5dc6d8a6b9562d804d76b9fd450c))
* **ingest:** accept caller CEP extensions via --extensions ([6b9e77f](https://github.com/GodSpeedAI/RealityTrace/commit/6b9e77fd5cd89ee0a3955ff2bf0196d5cc057013))
* **ingest:** accept caller CEP extensions via --extensions ([8c8edbb](https://github.com/GodSpeedAI/RealityTrace/commit/8c8edbb8e549318fb8196deb4bba186148d5aa5c))
* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* introduce graft CLI tool for codebase navigation and add project-level configuration ([f7fb1c3](https://github.com/GodSpeedAI/RealityTrace/commit/f7fb1c307e1f7ceb15468986330e5ca8c9248d19))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))
* **record-kinds:** register evidence.recorded for persisted E8 comparisons ([de45a8b](https://github.com/GodSpeedAI/RealityTrace/commit/de45a8ba9f002260200e04f392a157ad6b23aea3))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **envelope:** mark declared known omissions in omission_status ([c1b9dbb](https://github.com/GodSpeedAI/RealityTrace/commit/c1b9dbbb0654bc9f8b198dc62c772a220fbef57a))
* **evidence:** box the admitted comparison and refresh the t08 fixture ([2b85fe5](https://github.com/GodSpeedAI/RealityTrace/commit/2b85fe5fd7384f29647d8ce8dc9a79c5ae3d5ba3))

## [0.6.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.5.0...sxr-core-v0.6.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.4.0...sxr-core-v0.5.0) (2026-11-15)


### Features

* **contracts:** comparison profile, observed representation and residual v1 (WP-11) ([635b876](https://github.com/GodSpeedAI/RealityTrace/commit/635b8769dac6a77a87c84f4a7206e5fe06e584f1))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.3.0...sxr-core-v0.4.0) (2026-11-13)


### Features

* **evidence:** bind a frozen security-acceptance producer and name field-level differences ([8c95489](https://github.com/GodSpeedAI/RealityTrace/commit/8c9548990bd21f091e790a7d16c4eedf37f54a64))
* **evidence:** carry the exact context bundle identity into E8 ([0e2a97b](https://github.com/GodSpeedAI/RealityTrace/commit/0e2a97b4347c5dc6d8a6b9562d804d76b9fd450c))
* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **record-kinds:** register evidence.recorded for persisted E8 comparisons ([de45a8b](https://github.com/GodSpeedAI/RealityTrace/commit/de45a8ba9f002260200e04f392a157ad6b23aea3))


### Bug Fixes

* **envelope:** mark declared known omissions in omission_status ([c1b9dbb](https://github.com/GodSpeedAI/RealityTrace/commit/c1b9dbbb0654bc9f8b198dc62c772a220fbef57a))
* **evidence:** box the admitted comparison and refresh the t08 fixture ([2b85fe5](https://github.com/GodSpeedAI/RealityTrace/commit/2b85fe5fd7384f29647d8ce8dc9a79c5ae3d5ba3))

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.2.0...sxr-core-v0.3.0) (2026-09-25)


### Features

* **ingest:** accept caller CEP extensions via --extensions ([6b9e77f](https://github.com/GodSpeedAI/RealityTrace/commit/6b9e77fd5cd89ee0a3955ff2bf0196d5cc057013))
* **ingest:** accept caller CEP extensions via --extensions ([8c8edbb](https://github.com/GodSpeedAI/RealityTrace/commit/8c8edbb8e549318fb8196deb4bba186148d5aa5c))

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-core-v0.1.0...sxr-core-v0.2.0) (2026-09-25)


### Features

* introduce graft CLI tool for codebase navigation and add project-level configuration ([f7fb1c3](https://github.com/GodSpeedAI/RealityTrace/commit/f7fb1c307e1f7ceb15468986330e5ca8c9248d19))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))
