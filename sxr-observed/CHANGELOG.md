# Changelog

## [0.8.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.7.0...sxr-observed-v0.8.0) (2027-01-01)


### Features

* **observed:** keep the measured file's content digest ([#42](https://github.com/GodSpeedAI/RealityTrace/issues/42)) ([58cad3f](https://github.com/GodSpeedAI/RealityTrace/commit/58cad3f1f08cbb15839b816eec5435eba9baff8c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.3 to 0.8.0
  * dev-dependencies
    * sxr-ledger bumped from 0.7.1 to 0.7.2

## [0.7.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.6.0...sxr-observed-v0.7.0) (2026-12-23)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** accept optional correlation trace_id in interaction events (SEA-Forge[#142](https://github.com/GodSpeedAI/RealityTrace/issues/142)) ([#31](https://github.com/GodSpeedAI/RealityTrace/issues/31)) ([3fdbd81](https://github.com/GodSpeedAI/RealityTrace/commit/3fdbd81841f545722440cbeaa4691ac9759a87a9))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))
* **observed:** compare CLI test, input-set definition and release plumbing (WP-17) ([73748b5](https://github.com/GodSpeedAI/RealityTrace/commit/73748b57c8729e2f14fb3f1a7601194202f39dda))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** interaction-event ingest and observed derive (WP-16) ([2e862da](https://github.com/GodSpeedAI/RealityTrace/commit/2e862da2bd76427bf0a42e93bb6ebd9793d52618))
* **observed:** observed compare with three-way split, tail check and residuals (WP-17) ([5ae30c1](https://github.com/GodSpeedAI/RealityTrace/commit/5ae30c1f3099d3c18b6b3b8661443e585d1870cf))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))
* **observed:** verify emitter signatures and the WP-33 references binding ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([5fc4077](https://github.com/GodSpeedAI/RealityTrace/commit/5fc407785fddde8cb9940dd4558697233be4bf9d))


### Bug Fixes

* **observed:** reject weak Ed25519 keys and verify strictly ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([b0a8027](https://github.com/GodSpeedAI/RealityTrace/commit/b0a802712a4725fbd4be826251cad6c626c9dc5b))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.2 to 0.7.3
  * dev-dependencies
    * sxr-ledger bumped from 0.7.0 to 0.7.1

## [0.6.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.5.0...sxr-observed-v0.6.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** accept optional correlation trace_id in interaction events (SEA-Forge[#142](https://github.com/GodSpeedAI/RealityTrace/issues/142)) ([#31](https://github.com/GodSpeedAI/RealityTrace/issues/31)) ([3fdbd81](https://github.com/GodSpeedAI/RealityTrace/commit/3fdbd81841f545722440cbeaa4691ac9759a87a9))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))
* **observed:** compare CLI test, input-set definition and release plumbing (WP-17) ([73748b5](https://github.com/GodSpeedAI/RealityTrace/commit/73748b57c8729e2f14fb3f1a7601194202f39dda))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** interaction-event ingest and observed derive (WP-16) ([2e862da](https://github.com/GodSpeedAI/RealityTrace/commit/2e862da2bd76427bf0a42e93bb6ebd9793d52618))
* **observed:** observed compare with three-way split, tail check and residuals (WP-17) ([5ae30c1](https://github.com/GodSpeedAI/RealityTrace/commit/5ae30c1f3099d3c18b6b3b8661443e585d1870cf))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))
* **observed:** verify emitter signatures and the WP-33 references binding ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([5fc4077](https://github.com/GodSpeedAI/RealityTrace/commit/5fc407785fddde8cb9940dd4558697233be4bf9d))


### Bug Fixes

* **observed:** reject weak Ed25519 keys and verify strictly ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([b0a8027](https://github.com/GodSpeedAI/RealityTrace/commit/b0a802712a4725fbd4be826251cad6c626c9dc5b))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.1 to 0.7.2
  * dev-dependencies
    * sxr-ledger bumped from 0.6.0 to 0.7.0

## [0.5.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.4.0...sxr-observed-v0.5.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** accept optional correlation trace_id in interaction events (SEA-Forge[#142](https://github.com/GodSpeedAI/RealityTrace/issues/142)) ([#31](https://github.com/GodSpeedAI/RealityTrace/issues/31)) ([3fdbd81](https://github.com/GodSpeedAI/RealityTrace/commit/3fdbd81841f545722440cbeaa4691ac9759a87a9))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))
* **observed:** compare CLI test, input-set definition and release plumbing (WP-17) ([73748b5](https://github.com/GodSpeedAI/RealityTrace/commit/73748b57c8729e2f14fb3f1a7601194202f39dda))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** interaction-event ingest and observed derive (WP-16) ([2e862da](https://github.com/GodSpeedAI/RealityTrace/commit/2e862da2bd76427bf0a42e93bb6ebd9793d52618))
* **observed:** observed compare with three-way split, tail check and residuals (WP-17) ([5ae30c1](https://github.com/GodSpeedAI/RealityTrace/commit/5ae30c1f3099d3c18b6b3b8661443e585d1870cf))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))
* **observed:** verify emitter signatures and the WP-33 references binding ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([5fc4077](https://github.com/GodSpeedAI/RealityTrace/commit/5fc407785fddde8cb9940dd4558697233be4bf9d))


### Bug Fixes

* **observed:** reject weak Ed25519 keys and verify strictly ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([b0a8027](https://github.com/GodSpeedAI/RealityTrace/commit/b0a802712a4725fbd4be826251cad6c626c9dc5b))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.7.0 to 0.7.1
  * dev-dependencies
    * sxr-ledger bumped from 0.5.0 to 0.6.0

## [0.4.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.3.0...sxr-observed-v0.4.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** accept optional correlation trace_id in interaction events (SEA-Forge[#142](https://github.com/GodSpeedAI/RealityTrace/issues/142)) ([#31](https://github.com/GodSpeedAI/RealityTrace/issues/31)) ([3fdbd81](https://github.com/GodSpeedAI/RealityTrace/commit/3fdbd81841f545722440cbeaa4691ac9759a87a9))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))
* **observed:** compare CLI test, input-set definition and release plumbing (WP-17) ([73748b5](https://github.com/GodSpeedAI/RealityTrace/commit/73748b57c8729e2f14fb3f1a7601194202f39dda))
* **observed:** governed revision proposal, regression matrix and capability delta (WP-18, RealityTrace half) ([4930b7d](https://github.com/GodSpeedAI/RealityTrace/commit/4930b7d6704dc5572b2cb0d4fa83a0a751b095e9))
* **observed:** interaction-event ingest and observed derive (WP-16) ([2e862da](https://github.com/GodSpeedAI/RealityTrace/commit/2e862da2bd76427bf0a42e93bb6ebd9793d52618))
* **observed:** observed compare with three-way split, tail check and residuals (WP-17) ([5ae30c1](https://github.com/GodSpeedAI/RealityTrace/commit/5ae30c1f3099d3c18b6b3b8661443e585d1870cf))
* **observed:** sxr-observed ingest, compare and governed revision (WP-11/16/17/18) ([35f7dc5](https://github.com/GodSpeedAI/RealityTrace/commit/35f7dc5a4403af5020bb15dd1d178a7a556ce2f6))
* **observed:** verify emitter signatures and the WP-33 references binding ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([5fc4077](https://github.com/GodSpeedAI/RealityTrace/commit/5fc407785fddde8cb9940dd4558697233be4bf9d))


### Bug Fixes

* **observed:** reject weak Ed25519 keys and verify strictly ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([b0a8027](https://github.com/GodSpeedAI/RealityTrace/commit/b0a802712a4725fbd4be826251cad6c626c9dc5b))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.6.0 to 0.7.0
  * dev-dependencies
    * sxr-ledger bumped from 0.4.0 to 0.5.0

## [0.3.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.2.0...sxr-observed-v0.3.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **core:** public timestamp types in sxr-core and dependent crates (ClockPort, FixedClock, EnvelopeParts, RecordContext) changed from chrono::DateTime<Utc> to time::OffsetDateTime. Stored or formatted values containing a leap second are rejected.

### Features

* **core:** replace chrono with time, keeping every serialized byte ([#22](https://github.com/GodSpeedAI/RealityTrace/issues/22)) ([cda5fdf](https://github.com/GodSpeedAI/RealityTrace/commit/cda5fdf44d9bece6a35120c64d5e4098291bd773))
* **observed:** authenticated references verifier (WP-33) for qualified observations ([390630d](https://github.com/GodSpeedAI/RealityTrace/commit/390630dfedea671e6a1343eb1a76e2e95c5fb9e4))
* **observed:** carry the qualified measurement's references and qualification facts ([#201](https://github.com/GodSpeedAI/RealityTrace/issues/201)) ([ff7ac06](https://github.com/GodSpeedAI/RealityTrace/commit/ff7ac06faee292b21074e535ea8f3c576a223002))
* **observed:** carry the qualified measurement's references and qualification facts ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([7f4bf4b](https://github.com/GodSpeedAI/RealityTrace/commit/7f4bf4bd671bfacb505b8821ed055319077ed6f2))
* **observed:** verify emitter signatures and the WP-33 references binding ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([5fc4077](https://github.com/GodSpeedAI/RealityTrace/commit/5fc407785fddde8cb9940dd4558697233be4bf9d))


### Bug Fixes

* **observed:** reject weak Ed25519 keys and verify strictly ([#215](https://github.com/GodSpeedAI/RealityTrace/issues/215)) ([b0a8027](https://github.com/GodSpeedAI/RealityTrace/commit/b0a802712a4725fbd4be826251cad6c626c9dc5b))
* **observed:** return stored qualification on replay and require authenticated references ([#213](https://github.com/GodSpeedAI/RealityTrace/issues/213)) ([54df550](https://github.com/GodSpeedAI/RealityTrace/commit/54df5503e09c603db387a4cb482d64c5f619a906))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sxr-core bumped from 0.5.0 to 0.6.0
  * dev-dependencies
    * sxr-ledger bumped from 0.3.1 to 0.4.0

## [0.2.0](https://github.com/GodSpeedAI/RealityTrace/compare/sxr-observed-v0.1.0...sxr-observed-v0.2.0) (2026-11-15)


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
  * dev-dependencies
    * sxr-ledger bumped from 0.3.0 to 0.3.1
