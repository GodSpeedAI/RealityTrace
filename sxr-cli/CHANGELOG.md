# Changelog

## [0.7.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.6.4...realitytrace-v0.7.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* **settlement:** mixed evidence is partially_settled, debt requires a settled outcome, and unknown threshold kinds are refused.

### Bug Fixes

* **settlement:** apply the declared threshold and never settle over a contradiction ([#40](https://github.com/GodSpeedAI/RealityTrace/issues/40)) ([4209c9d](https://github.com/GodSpeedAI/RealityTrace/commit/4209c9d4a81a97a812d9eaec98f33ce2b6edef23))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.3 to 0.8.0
    * sxr-ledger bumped from 0.7.1 to 0.7.2
    * sxr-git bumped from 0.5.2 to 0.5.3
    * sxr-df bumped from 0.3.6 to 0.3.7
    * sxr-verify bumped from 0.8.0 to 0.8.1
    * sxr-observed bumped from 0.7.0 to 0.8.0

## [0.6.4](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.6.3...realitytrace-v0.6.4) (2026-12-23)


### Bug Fixes

* **cli:** enrolling a repository again returns its enrollment ([#37](https://github.com/GodSpeedAI/RealityTrace/issues/37)) ([892847e](https://github.com/GodSpeedAI/RealityTrace/commit/892847e9bcf05e50cba8b04e379b4245ab1fd0d2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.2 to 0.7.3
    * sxr-ledger bumped from 0.7.0 to 0.7.1
    * sxr-git bumped from 0.5.1 to 0.5.2
    * sxr-df bumped from 0.3.5 to 0.3.6
    * sxr-verify bumped from 0.7.0 to 0.8.0
    * sxr-observed bumped from 0.6.0 to 0.7.0

## [0.6.3](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.6.2...realitytrace-v0.6.3) (2026-12-22)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.1 to 0.7.2
    * sxr-ledger bumped from 0.6.0 to 0.7.0
    * sxr-git bumped from 0.5.0 to 0.5.1
    * sxr-df bumped from 0.3.4 to 0.3.5
    * sxr-verify bumped from 0.6.0 to 0.7.0
    * sxr-observed bumped from 0.5.0 to 0.6.0

## [0.6.2](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.6.1...realitytrace-v0.6.2) (2026-12-18)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.0 to 0.7.1
    * sxr-ledger bumped from 0.5.0 to 0.6.0
    * sxr-git bumped from 0.4.0 to 0.5.0
    * sxr-df bumped from 0.3.3 to 0.3.4
    * sxr-verify bumped from 0.5.0 to 0.6.0
    * sxr-observed bumped from 0.4.0 to 0.5.0

## [0.6.1](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.6.0...realitytrace-v0.6.1) (2026-12-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.6.0 to 0.7.0
    * sxr-ledger bumped from 0.4.0 to 0.5.0
    * sxr-git bumped from 0.3.0 to 0.4.0
    * sxr-df bumped from 0.3.2 to 0.3.3
    * sxr-verify bumped from 0.4.0 to 0.5.0
    * sxr-observed bumped from 0.3.0 to 0.4.0

## [0.6.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.5.0...realitytrace-v0.6.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **cli:** --trusted-emitters trust config for observed ingest ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([3e388ba](https://github.com/GodSpeedAI/RealityTrace/commit/3e388ba1e00b92a48f5f5b087e577e9370b5e590))
* **cli:** add evidence anchor mint for host-measured ids (SEA-Forge[#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([3af34d2](https://github.com/GodSpeedAI/RealityTrace/commit/3af34d25d6c16c7e6f6ea494b47ed2cca6574db0))
* **cli:** evidence anchor mint for host-measured ids (SEA-Forge[#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([cd39957](https://github.com/GodSpeedAI/RealityTrace/commit/cd39957a22702fa9794c64e57511164153290fa8))
* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))


### Bug Fixes

* **cli:** classify evidence anchor validation by type, not message text (SEA-Forge[#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([bb17969](https://github.com/GodSpeedAI/RealityTrace/commit/bb179690348d92ed525701a64d1814f524fa4b7b))
* **deps:** patch URL and SQLite advisories ([#25](https://github.com/GodSpeedAI/RealityTrace/issues/25)) ([1151d0b](https://github.com/GodSpeedAI/RealityTrace/commit/1151d0b3361a0c839f23b4e5da705d633c64ac40))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.5.0 to 0.6.0
    * sxr-ledger bumped from 0.3.1 to 0.4.0
    * sxr-git bumped from 0.2.3 to 0.3.0
    * sxr-df bumped from 0.3.1 to 0.3.2
    * sxr-verify bumped from 0.3.1 to 0.4.0
    * sxr-observed bumped from 0.2.0 to 0.3.0

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.4.0...realitytrace-v0.5.0) (2026-11-15)


### Features

* **observed:** compare CLI test, input-set definition and release plumbing (WP-17) ([73748b5](https://github.com/GodSpeedAI/RealityTrace/commit/73748b57c8729e2f14fb3f1a7601194202f39dda))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** interaction-event ingest and observed derive (WP-16) ([2e862da](https://github.com/GodSpeedAI/RealityTrace/commit/2e862da2bd76427bf0a42e93bb6ebd9793d52618))
* **observed:** observed compare with three-way split, tail check and residuals (WP-17) ([5ae30c1](https://github.com/GodSpeedAI/RealityTrace/commit/5ae30c1f3099d3c18b6b3b8661443e585d1870cf))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.4.0 to 0.5.0
    * sxr-ledger bumped from 0.3.0 to 0.3.1
    * sxr-git bumped from 0.2.2 to 0.2.3
    * sxr-df bumped from 0.3.0 to 0.3.1
    * sxr-verify bumped from 0.3.0 to 0.3.1
    * sxr-observed bumped from 0.1.0 to 0.2.0

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.3.0...realitytrace-v0.4.0) (2026-11-13)


### Features

* **ingest:** agent-event-v1 ingest, journey_check events, and ledger tail-verify fix ([#13](https://github.com/GodSpeedAI/RealityTrace/issues/13)) ([b616335](https://github.com/GodSpeedAI/RealityTrace/commit/b616335136bf363ab5b4215a6b74e17575b0e66f))
* **packaging:** precompiled native binaries for Linux, macOS, and Windows ([#12](https://github.com/GodSpeedAI/RealityTrace/issues/12)) ([4d154b1](https://github.com/GodSpeedAI/RealityTrace/commit/4d154b12da03243cf813822218110dc1632dc9da))
* **sxr-df:** fail closed on unsupported DomainForge compiler version ([7e7b1ab](https://github.com/GodSpeedAI/RealityTrace/commit/7e7b1ab5bd5927b3a2ef761f4cbab113475685b7))
* **verify:** persist when a verifier ran (started_at, completed_at) ([#10](https://github.com/GodSpeedAI/RealityTrace/issues/10)) ([1234b2b](https://github.com/GodSpeedAI/RealityTrace/commit/1234b2b9b19b05955fc2486f212ae59811b0c3ea))


### Bug Fixes

* **ingest:** accept the "json" --stdin-format spelling Cognate's outbox sends ([#14](https://github.com/GodSpeedAI/RealityTrace/issues/14)) ([90eff85](https://github.com/GodSpeedAI/RealityTrace/commit/90eff8595c80788a23970da5f112a0ff3a15092a))
* **ledger:** read-only ledger commands never create a ledger ([#6](https://github.com/GodSpeedAI/RealityTrace/issues/6)) ([1c9f220](https://github.com/GodSpeedAI/RealityTrace/commit/1c9f2209dc58d31d9f1bc19ce51da6b5efbe235b))
* **verify:** run the verifier the plan names; add command@1 and a target digest ([#9](https://github.com/GodSpeedAI/RealityTrace/issues/9)) ([89c1ea4](https://github.com/GodSpeedAI/RealityTrace/commit/89c1ea448b7bb2aa56a4e5e2449554ec45f96435))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.3.0 to 0.4.0
    * sxr-ledger bumped from 0.2.1 to 0.3.0
    * sxr-git bumped from 0.2.1 to 0.2.2
    * sxr-df bumped from 0.2.1 to 0.3.0
    * sxr-verify bumped from 0.2.1 to 0.3.0

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.2.0...realitytrace-v0.3.0) (2026-09-25)


### Features

* **ingest:** accept caller CEP extensions via --extensions ([6b9e77f](https://github.com/GodSpeedAI/RealityTrace/commit/6b9e77fd5cd89ee0a3955ff2bf0196d5cc057013))
* **ingest:** accept caller CEP extensions via --extensions ([8c8edbb](https://github.com/GodSpeedAI/RealityTrace/commit/8c8edbb8e549318fb8196deb4bba186148d5aa5c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.2.0 to 0.3.0
    * sxr-ledger bumped from 0.2.0 to 0.2.1
    * sxr-git bumped from 0.2.0 to 0.2.1
    * sxr-df bumped from 0.2.0 to 0.2.1
    * sxr-verify bumped from 0.2.0 to 0.2.1

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/realitytrace-v0.1.0...realitytrace-v0.2.0) (2026-09-25)


### Features

* introduce graft CLI tool for codebase navigation and add project-level configuration ([f7fb1c3](https://github.com/GodSpeedAI/RealityTrace/commit/f7fb1c307e1f7ceb15468986330e5ca8c9248d19))
* **release:** configure RealityTrace packaging, crates.io publishing, and Release Please workflow ([bce6378](https://github.com/GodSpeedAI/RealityTrace/commit/bce6378c83b49d03369767f70512c9c92258cc02))


### Bug Fixes

* **release:** specify explicit path and version for workspace dependencies to enable automated release-please bumping ([8e9fce9](https://github.com/GodSpeedAI/RealityTrace/commit/8e9fce97b1b16afe57e607241342b56069d16ec9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.1.0 to 0.2.0
    * sxr-ledger bumped from 0.1.0 to 0.2.0
    * sxr-git bumped from 0.1.0 to 0.2.0
    * sxr-df bumped from 0.1.0 to 0.2.0
    * sxr-verify bumped from 0.1.0 to 0.2.0
