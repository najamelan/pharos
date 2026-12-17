# Pharos Changelog

## [Unreleased]

  [Unreleased]: https://github.com/najamelan/pharos/compare/0.6.0...dev


## [0.6.0] - 2026-12-17

  [0.6.0]: https://github.com/najamelan/pharos/compare/0.5.3...0.6.0

### Changed

  - **BREAKING CHANGE**: `Observable::observe` is no longer async, it returns
    `Result<Events<Event>, Self::Error>`. Remove the `.await` when calling it, and the boxing of the
    future in your implementations. `SharedPharos::observe_shared` is no longer async either.
    `ObservableLocal` and the `Observe` and `ObserveLocal` future types are removed, they only existed
    because the future returned by `observe` had to be `Send` or not.

    Version 0.5.0 made `observe` async for `SharedPharos`: it kept `Pharos` behind one async mutex,
    because notifying holds the lock while it waits for room in bounded channels, and a lock held while
    waiting can't block the thread on wasm. Observing had to lock that same mutex, so it had to be async
    too. As a consequence, observing also had to wait as long as any bounded observer was full.

    `SharedPharos` now uses two locks. An async one only puts notify calls in line, so they still wait for
    each other and back pressure works as before. `Pharos` itself is behind a second lock that is only
    held for operations that never wait, so observing doesn't need to be async anymore, and it no longer
    waits for full observers. That lock spins instead of blocking the thread, as the main thread of a
    browser is not allowed to block with multi-threaded wasm.

    It also fixes a pitfall: `observe` used to do nothing until awaited, so events sent in between were
    missed.

    The trade-offs:
    - An implementation of `Observable` can no longer wait (eg. for IO) before it accepts an observer.
      No implementation we know of did, they all forward to `Pharos` or `SharedPharos`.
    - Filters, and `Clone` and `Drop` of events, run while `SharedPharos` holds its lock. They must not
      call `observe_shared` on the same `SharedPharos`, it would spin forever.
    - If one of those panics, `SharedPharos` keeps working. The event will only have reached some of the
      observers.

  - BREAKING: `Channel` is now `#[non_exhaustive]` instead of having a `__NonExhaustive__` variant.
    Passing that variant to `observe` panicked.
  - The types and traits no longer require `Event: Clone + 'static + Send`. Only sending requires
    `Clone`.
  - Closing a `Pharos` now drops all observers, which frees their filters and the storage. They still
    receive the events in their channel before their stream ends, like before.
  - Sending gives the event itself to the last observer instead of a clone.

### Fixed

  - The slot of an observer that was found to be disconnected while sending was never reused, so with
    observers coming and going, the storage of `Pharos` kept growing and sending got slower.
  - Formatting a `PharErr` of kind `ErrorKind::Closed` (eg. printing the error of a send after close)
    panicked with `unreachable!()`.
  - Documentation: links to an alpha of futures-preview, minimal rustc version, stale notes and TODOs,
    the `ObserveConfig` example now awaits the futures, typos. Document that filters run in the task
    that sends, and what happens when they panic.

### Updated

  - Rust edition 2024. This requires Rust 1.85.
  - futures to the latest 0.3.


## [0.5.3] - 2021-10-31

  [0.5.3]: https://github.com/najamelan/pharos/compare/0.5.2...0.5.3

### Fixed

  - require std feature on futures for channel dependency
  - improve CI.
  - update to edition 2021
  - clean up some rustdoc features

## [0.5.2] - 2021-06-10

  [0.5.2]: https://github.com/najamelan/pharos/compare/0.5.1...0.5.2

### Fixed

  - Remove external_doc for rustdoc 1.54. Thanks to @rajivshah3


## 0.5.1 - 2021-02-18

- Add `ObservableLocal` for observable types that are `!Send`.

## 0.5.0 - 2021-02-17

- **BREAKING CHANGE**: `Observable::observe` is now an async function. This was needed to make it possible to send
  events to a pharos object from different async tasks. So far notifying was async, but observing was not. However
  in order to be able to use a mutex, we need both operations to be one or the other. On wasm, one cannot block the
  thread hence the choice for an async mutex, but in order to lock that we have to be in async context.
  A new helper type `SharedPharos` has been introduced to conveniently use pharos from a shared reference.
- **BREAKING CHANGE**: rename `pharos::Error` to `PharErr`. I want to move away from types that are just called `Error`.
  This allows conveniently exporting the error type at crate level.
- no longer depend on futures-channel appart from the main futures lib. It's annoying if a dependant crate
  want's to patch futures in Cargo.toml.
- move to github actions after travis becomes a paid service.

## 0.4.2 - 2019-11-13

- drop dependency on log.

## 0.4.1 - 2019-11-13

- update dependencies to futures 0.3.1.
- CI testing on stable rust.

## 0.4.0 - 2019-09-28

- **BREAKING CHANGE**: The notify function had a sub optimal implemetation and did not allow notifying observers
  from within `poll_*` functions. It has been replaced with an implementation of Sink on Pharos.
- got rid of dependency on pin_project.
- as Error::kind returns a reference to the error kind, you can now compare `ErrorKind::SomeVariant == err.kind()` without having to write: `&ErrorKind::SomeVariant == err.kind()`.
- updated to futures-preview 0.3.0-alpha.19

## 0.3.2 - 2019-09-23

- check spelling

## 0.3.1 - 2019-09-23

- **BREAKING CHANGE**: Last minute change of heart. I removed two API methods whose only "merit" was
to hide a Box::new from the user.
- fix docs.rs showing readme

## 0.3.0 - 2019-09-23 - yanked

**BREAKING CHANGE**: This is an almost complete rewrite with a much improved API, documentation, ...

- Only have one Observable trait that takes options rather than UboundedObservable.
- Allow filtering events with a predicate.
- Many small improvements.

Please have a look at the readme and the API docs for more.

## 0.2.2 - 2019-08-26

- update to futures 0.3.0-alpha.18
- remove async_await feature (from 1.39 this crate should compile on stable)

## 0.2.1 - 2019-08-02

- remove `await_macro` feature use and convert to new await syntax.
- implement `Default` for `Pharos`.


## 0.2.0 - 2019-07-18

- **BREAKING CHANGE**:  Update dependencies. The Futures library has some changes, which introduce a breaking change. Bounded channels are no longer queue_size + 1. They now are queue_size. This means that `Observable::observe( queue_size: usize )` will now yield a `futures::channel::Receiver` of the exact `queue_size`.
