# Rust Guidelines — Merged Reference

A project-agnostic merge of three upstream Rust guideline collections and one
book into one document, organized by topic rather than by source. Every rule
from every collection is present, cited by its upstream ID so it can be
traced back. Rules
added locally carry an `S-*` ID and are listed with their sources below.

This file contains **no project-specific content** — it is meant to be copied
into any Rust project as-is. Project-specific architecture, conventions,
and known gaps belong in that project's `AGENTS.md`.

## Sources

| Source | Commit | Date | Scope |
|---|---|---|---|
| [rust-lang/api-guidelines](https://github.com/rust-lang/api-guidelines) | `97a0969cb07fe4cabb0eed8a56234053f47d83dc` | 2025-07-07 | 55 `C-*` rules, 11 categories — the official Rust API design checklist |
| [leonardomso/rust-skills](https://github.com/leonardomso/rust-skills) | `0e94a9e517cb2539bfd30694f5d785f610c27374` | 2026-11-26 | 268 rules, 26 categories — idiomatic/fast/safe Rust for AI agents (Rust 1.100, edition 2024) |
| [microsoft/rust-guidelines](https://github.com/microsoft/rust-guidelines) | `28f83063c12243ff21247bf19f7d746328b5c293` | 2026-11-30 | 90 `M-*` rules, 13 categories — "Pragmatic Rust Guidelines" |
| [nnethercote/perf-book](https://github.com/nnethercote/perf-book) | `bc7cb0d1bca9561dda9effd0f3d86112eab3e948` | 2026-11-04 | The Rust Performance Book, 20 chapters. It has no rule IDs, so its points are carried as `S-*` rules that name their chapter; points the other sources cover are not repeated |

Last compared with upstream on 2026-12-16; api-guidelines had no commits after
the one listed. Statements below of the form "since Rust 1.x" come from
rust-skills. Those marked *checked* were compiled on Rust 1.100.1 when they
were added here.

Rule-ID conventions used throughout: `C-*` = api-guidelines,
`M-*` = microsoft/rust-guidelines, `lowercase-hyphenated` = rust-skills,
`S-*` = local additions.

### Local additions

Each `S-*` rule refines or extends the upstream rules. Where one changes an
upstream rule, the text says so at that rule. "Measured" means the claim was
checked on a real workspace when the rule was added; the others rest on the
cited source.

| Rule | Section | Basis |
|---|---|---|
| `S-STRUCTURED-ERRORS` | §5.1 | [Why Use Structured Errors in Rust Applications?](https://home.expurple.me/posts/why-use-structured-errors-in-rust-applications/) — one team's experience on a ~50k-line server |
| `S-ERROR-EXIT-CODE` | §5.1 | Same article; `std::process::Termination` |
| `S-FFI-BUILD` | §7 | [How we wrap external C and C++ libraries in Rust](https://www.evolvebenchmark.com/blog-posts/how-we-wrap-external-c-and-cpp-libraries-in-rust) |
| `S-CPU-RUNTIME` | §9.2 | [Using Rustlang's Async Tokio Runtime for CPU-Bound Tasks](https://thenewstack.io/using-rustlangs-async-tokio-runtime-for-cpu-bound-tasks/) — InfluxDB IOx, 2022 |
| `S-CHANNEL-BRIDGE` | §9.2 | [crossfire](https://github.com/frostyplanet/crossfire-rs); its benchmarks are its own |
| `S-CONCURRENCY-CHECKED` | §9.1 | [loom](https://github.com/tokio-rs/loom), [shuttle](https://github.com/awslabs/shuttle), [Kani feature support](https://model-checking.github.io/kani/rust-feature-support.html) |
| `S-PROFILE-TOOLS`, `S-PROFILE-DEBUG-INFO` | §14 | [The Rust Performance Book: Profiling](https://nnethercote.github.io/perf-book/profiling.html); [pprof-rs](https://github.com/tikv/pprof-rs) |
| `S-BENCH-VALID` | §14 | [The Rust Performance Book: Benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html); Mytkowicz et al., *Producing Wrong Data Without Doing Anything Obviously Wrong*, ASPLOS 2009 |
| `S-LTO-BY-SIZE`, `S-STRIP-RELEASE` | §14 | Measured |
| `S-DEV-DEBUG` | §14 | Cargo profile documentation; the Performance Book's build configuration chapter reports dev builds up to 20–40% faster with debug info off, and most of that with line tables only. Not measured here |
| `S-LINT-PANIC-FAMILY` | §15 | Clippy restriction lints enforcing §5.2 |
| `S-NEXTEST`, `S-NO-RETRIES`, `S-QUIET-SUCCESS` | §16 | [cargo-nextest](https://nexte.st/) configuration |
| `S-TESTS-EXECUTED` | §16 | Measured: a test command can exit 0 having run nothing |
| `S-MUTATION` | §16 | [cargo-mutants](https://mutants.rs/); measured |
| `S-PROOF-HARNESS`, `S-PROOF-NEEDS-TEST`, `S-PROOF-NOT-VACUOUS` | §16 | [Kani](https://model-checking.github.io/kani/); measured |
| `S-TOOLCHAIN-PIN`, `S-MSRV-VERIFIERS` | §18 | rustup toolchain files; measured against Kani |
| `S-PUBLISH-AGE`, `S-LOCKFILE` | §18 | Cargo registry configuration; measured |
| `S-TOOL-PINS` | §18 | Design choice |
| `S-ALLOC-MEASURE`, `S-ALLOC-REGRESSION`, `S-COW-MIXED`, `S-RC-SHARED` | §8.1 | [Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html) |
| `S-TYPE-SIZE` | §8.1 | [Type Sizes](https://nnethercote.github.io/perf-book/type-sizes.html) |
| `S-VEC-OPS` | §8.2 | [Standard Library Types](https://nnethercote.github.io/perf-book/standard-library-types.html) |
| `S-HASHER-MEASURED` | §8.2 | [Hashing](https://nnethercote.github.io/perf-book/hashing.html); the figures are rustc's own |
| `S-LOCK-STD-FIRST` | §9.1 | [Standard Library Types](https://nnethercote.github.io/perf-book/standard-library-types.html) |
| `S-WRAPPER-GROUP` | §9.1 | [Wrapper Types](https://nnethercote.github.io/perf-book/wrapper-types.html) |
| `S-LOG-COST` | §13 | [Logging and Debugging](https://nnethercote.github.io/perf-book/logging-and-debugging.html) |
| `S-PERF-ORDER`, `S-PERF-COMMENT` | §14 | [General Tips](https://nnethercote.github.io/perf-book/general-tips.html) |
| `S-BUILD-MEASURED`, `S-PANIC-ABORT`, `S-OPT-SIZE`, `S-CUSTOM-PROFILE`, `S-FAST-LINKER`, `S-ALLOCATOR-MEASURED`, `S-PGO-TOOLING` | §14 | [Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html) |
| `S-INLINE-MEASURED` | §14 | [Inlining](https://nnethercote.github.io/perf-book/inlining.html) |
| `S-ASM-CHECK` | §14 | [Machine Code](https://nnethercote.github.io/perf-book/machine-code.html) |
| `S-BOUNDS-SAFE` | §14 | [Bounds Checks](https://nnethercote.github.io/perf-book/bounds-checks.html) |
| `S-ITER-ALLOC` | §14 | [Iterators](https://nnethercote.github.io/perf-book/iterators.html) |
| `S-LAZY-FALLBACK` | §14 | [Standard Library Types](https://nnethercote.github.io/perf-book/standard-library-types.html) |
| `S-IO-FLUSH`, `S-IO-LOCK`, `S-LINES-REUSE` | §14 | [I/O](https://nnethercote.github.io/perf-book/io.html); [Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html) |
| `S-CLIPPY-PERF`, `S-DISALLOWED-TYPES` | §15 | [Linting](https://nnethercote.github.io/perf-book/linting.html) |
| `S-COMPILE-TIMINGS`, `S-GENERIC-INNER` | §18 | [Compile Times](https://nnethercote.github.io/perf-book/compile-times.html) |

Rules whose basis is a chapter of [The Rust Performance Book](https://nnethercote.github.io/perf-book/) by
Nicholas Nethercote and contributors were taken from the commit listed under
Sources. They are restated here, not measured, unless the rule says
otherwise.

**The golden rule** (from microsoft/rust-guidelines): *each item exists for a
reason; it is the spirit that counts, not the letter.* Also
`M-UPSTREAM-GUIDELINES`: follow the upstream Rust API Guidelines, Style Guide,
Design Patterns, and Undefined Behavior reference — these three collections
supplement, not replace, them.

---

## 1. Naming

### 1.1 Casing and identifiers

- **Casing conforms to RFC 430** (`C-CASE`, `name-types-camel`,
  `name-variants-camel`, `name-funcs-snake`, `name-consts-screaming`):

  | Item | Convention |
  |---|---|
  | Modules | `snake_case` |
  | Types, traits, enum variants | `UpperCamelCase` |
  | Functions, methods, local variables | `snake_case` |
  | Statics, constants | `SCREAMING_SNAKE_CASE` |
  | Macros | `snake_case!` |
  | Type parameters | concise `UpperCamelCase`, usually a single letter: `T` |
  | Lifetimes | short lowercase: `'a`, `'de`, `'src` |
  | General constructors | `new` or `with_more_details` |
  | Conversion constructors | `from_some_other_type` |

- **Acronyms count as one word** (`C-CASE`, `name-acronym-word`): `Uuid` not
  `UUID`, `Stdin` not `StdIn`, `HttpServer` not `HTTPServer`; lower-cased in
  `snake_case` (`is_xid_start`).
- In `snake_case`/`SCREAMING_SNAKE_CASE`, a "word" is never a single letter
  unless it's the last one: `btree_map` (not `b_tree_map`), but `PI_2` (not
  `PI2`) (`C-CASE`).
- **Type parameters** are single uppercase letters — `T`, `E`, `K`, `V`
  (`name-type-param-single`); **lifetimes** are short and conventional
  (`name-lifetime-short`).
- **Crate names carry no `-rs`/`-rust` suffix or prefix** (`C-CASE`,
  `name-crate-no-rs`) — every crate is Rust; it serves no purpose to say so.
- **Names of items are short** (`M-SHORT-NAMES`) — avoid compounding more than
  ~2 words; don't bake module or crate information into a name prefix.
- **Names are free of weasel words** (`M-WEASEL-WORDS`, `name-weasel-words`) — avoid `Service`,
  `Manager`, `Factory` as a type's whole identity.
- **Names use a consistent word order** (`C-WORD-ORDER`) — `std`'s error types
  use verb-object-error (`JoinPathsError`, `ParseBoolError`,
  `RecvTimeoutError`), so a new one would be `ParseAddrError`, not
  `AddrParseError`. The particular order matters less than consistency within
  the crate and with `std`.

### 1.2 Conversions and accessors

- **Ad-hoc conversions follow `as_`/`to_`/`into_`** (`C-CONV`, `name-as-free`,
  `name-to-expensive`, `name-into-ownership`):

  | Prefix | Cost | Ownership |
  |---|---|---|
  | `as_` | Free | borrowed → borrowed |
  | `to_` | Expensive | borrowed → borrowed, borrowed → owned (non-`Copy`), owned → owned (`Copy`) |
  | `into_` | Variable | owned → owned (non-`Copy`) |

  `as_`/`into_` typically *decrease abstraction* (expose or deconstruct the
  underlying representation); `to_` stays at the same abstraction level while
  doing work. `Path::to_str` is `to_`, not `as_`, precisely because it performs
  a UTF-8 check.
- A type wrapping a single value to add semantics (buffering, encoding, atomic
  access) exposes it via **`into_inner()`** (`C-CONV`) — `BufReader`,
  `GzDecoder`, `AtomicBool`.
- Where a `mut` qualifier is part of the return type, it appears where it would
  in the type: **`as_mut_slice`**, not `as_slice_mut` (`C-CONV`).
- **Getters omit `get_`** (`C-GETTER`, `name-no-get-prefix`): `fn first(&self)
  -> &First`, `fn first_mut(&mut self)`. `get` is reserved for the single
  obvious thing a type could yield (`Cell::get`). Validating getters pair with
  `unsafe fn *_unchecked` siblings:
  ```rust
  fn get(&self, index: K) -> Option<&V>;
  fn get_mut(&mut self, index: K) -> Option<&mut V>;
  unsafe fn get_unchecked(&self, index: K) -> &V;
  unsafe fn get_unchecked_mut(&mut self, index: K) -> &mut V;
  ```
  The getter/conversion line can be subtle: `TempDir::path` is a getter,
  `TempDir::into_path` is a conversion that transfers cleanup responsibility.
- **Boolean-returning methods** use `is_`/`has_`/`can_`/`should_`
  (`name-is-has-bool`).
- **Conversions live on the most specific type involved** (`C-CONV-SPECIFIC`) —
  `str` (more specific than `&[u8]`) owns both `as_bytes` and `from_utf8`. When
  in doubt prefer `to_`/`as_`/`into_` over `from_`, since they're more ergonomic
  and chainable.

### 1.3 Iterators

- **Collection iterator methods are `iter`/`iter_mut`/`into_iter`** (`C-ITER`,
  `name-iter-method`), per RFC 199, with `IntoIterator` implemented for the
  owned type, `&` and `&mut`:
  ```rust
  fn iter(&self) -> Iter             // Iterator<Item = &U>
  fn iter_mut(&mut self) -> IterMut  // Iterator<Item = &mut U>
  fn into_iter(self) -> IntoIter     // Iterator<Item = U>
  ```
  This applies to conceptually homogeneous collections. `str` is a counterexample
  — being UTF-8-guaranteed bytes is more nuanced, so it offers `bytes()` and
  `chars()` instead. Applies to methods, not free functions.
- **Iterator type names match the producing method** (`C-ITER-TY`,
  `name-iter-type-match`): `into_iter()` → `IntoIter`, `keys()` → `Keys`. These
  read best prefixed by their module (`vec::IntoIter`).

### 1.4 Features

- **Feature names are free of placeholder words** (`C-FEATURE`) — name it `std`,
  never `use-std`/`with-std`. This matches Cargo's implicit features for
  optional dependencies (an optional `serde` dep yields a feature named
  `serde`). Since Cargo requires features to be additive, a negatively-named
  feature like `no-abc` is essentially never correct.

---

## 2. Ownership and borrowing

- **Prefer borrowing over cloning** (`own-borrow-over-clone`) — `&T` wherever
  the callee doesn't need ownership; clone to store, to send across threads
  or to share. Not every clone is costly: `Arc::clone` bumps a count and
  `Copy` types are copied bitwise.
- **Accept the widest useful borrow**: `&[T]` not `&Vec<T>`, `&str` not
  `&String`, `&Path` not `&PathBuf` (`own-slice-over-vec`). `&Path` does not
  accept a `&str`; `impl AsRef<Path>` does.
- **Caller decides where to copy and place data** (`C-CALLER-CONTROL`): if a
  function needs ownership, take it by value rather than borrowing and cloning
  internally; if it doesn't, borrow rather than taking ownership and dropping.
  Don't use a `Copy` bound as a way of *signalling* that copies are cheap —
  bound on it only when actually needed.
- **Shared ownership**: `Arc<T>` across threads (`own-arc-shared`), `Rc<T>`
  single-threaded (`own-rc-single-thread`). `Arc` shares the handle only:
  `Arc<T>` is `Send` and `Sync` just when `T` is, so `Arc<RefCell<T>>` still
  cannot cross threads. Start with plain ownership and add `Rc` when a second
  owner appears; an `Rc` field makes a library type `!Send`.
- **Interior mutability**: `Mutex<T>` across threads (`own-mutex-interior`),
  `RwLock<T>` when reads greatly outnumber writes (`own-rwlock-readers`),
  `RefCell<T>` single-threaded (`own-refcell-interior`). `std::sync::RwLock`
  promises no priority between readers and writers; it depends on the
  platform. `RwLockWriteGuard::downgrade` (since Rust 1.92, *checked*) turns
  a write guard into a read guard with no gap for another writer.
- **`Cow<'a, T>` for conditional ownership** (`own-cow-conditional`) — borrow in
  the common case, clone only when mutation is needed. `to_mut` keeps the
  `Cow` and clones once if it was borrowed; `into_owned` consumes it. `Cow`
  saves the allocation only on the path that leaves the data unchanged.
- **`Copy` for small simple types** (`own-copy-small`); **move large types**
  rather than copying, `Box` them if moves get expensive (`own-move-large`);
  reserve explicit `Clone` for types where copying has real cost
  (`own-clone-explicit`).
- **Rely on lifetime elision**; add explicit lifetimes only when required
  (`own-lifetime-elision`).
- **Prefer iterators over manual indexing** (`perf-iter-over-index`) —
  `for x in &v`, `zip`, `first()`, `last()`; `enumerate()` when the index is
  needed beside the item.

---

## 3. API design, type safety, and conversions

### 3.1 Trait implementations

- **Types eagerly implement common traits** (`C-COMMON-TRAITS`,
  `api-common-traits`): `Copy`, `Clone`, `Eq`, `PartialEq`, `Ord`, `PartialOrd`,
  `Hash`, `Debug`, `Display`, `Default`. Rust's orphan rule means downstream
  crates *cannot* add these later — if you don't implement them, nobody can
  (short of a newtype workaround).
- **All public types implement `Debug`** (`C-DEBUG`, `M-PUBLIC-DEBUG`) —
  exceptions should be rare; use a custom impl rather than derive when the type
  holds sensitive data. **`Debug` output is never empty** (`C-DEBUG-NONEMPTY`):
  even conceptually empty values render as `""`, `[]`, etc.
- **Public types meant to be read implement `Display`** (`M-PUBLIC-DISPLAY`).
  Never swap `Display`/`Debug` roles — `Display` is user-facing, `Debug` is
  diagnostic (`type-display-vs-debug`).
- **Types are `Send` and `Sync` where possible** (`C-SEND-SYNC`,
  `M-TYPES-SEND`, `api-types-send`) — needed for Tokio and behind runtime abstractions. These are
  auto-derived; when a type manipulates raw pointers, verify its `Send`/`Sync`
  status actually reflects its thread safety, and lock it in with a test:
  ```rust
  #[test]
  fn test_send() { fn assert_send<T: Send>() {} assert_send::<MyType>(); }
  #[test]
  fn test_sync() { fn assert_sync<T: Sync>() {} assert_sync::<MyType>(); }
  ```
  Document the invariants whenever `Send`/`Sync` is implemented manually
  (`unsafe-send-sync-manual`).
- **Collections implement `FromIterator` and `Extend`** (`C-COLLECT`,
  `api-impl-fromiterator`, `M-COLLECTION-TRAITS`) — plus `IntoIterator` for all
  three reference forms. This is what makes `.collect()`, `.partition()`,
  `.unzip()` work.
- **Data structures implement Serde's `Serialize`/`Deserialize`** (`C-SERDE`) —
  see §11.
- **Binary number types provide `Hex`/`Octal`/`Binary` formatting**
  (`C-NUM-FMT`, `type-numeric-fmt`) — implement for any numeric type you'd
  bitwise-manipulate (`|`, `&`), especially bitflags; a quantity type like
  `struct Nanoseconds(u64)` doesn't need it.
- **Only smart pointers implement `Deref`/`DerefMut`** (`C-DEREF`,
  `type-deref-coercion`) — the `Deref` rules exist to serve smart pointers and
  interact with method resolution; using them for convenience on a
  non-pointer-like type is a trap.
- **Smart pointers do not add inherent methods** (`C-SMART-PTR`) — that's why
  it's `Box::into_raw(b)` and not `b.into_raw()`: an inherent method on
  `Box<T>` would be ambiguous at the call site with methods on `T` reached
  through `Deref`.
- **Operator overloads are unsurprising** (`C-OVERLOAD`,
  `api-operator-overload`) — implement `Mul` only for something that resembles
  multiplication and shares its expected properties (e.g. associativity).

### 3.2 Conversion traits

- **Conversions use `From`, `AsRef`, `AsMut`** (`C-CONV-TRAITS`) — plus
  `TryFrom` for fallible ones (`conv-tryfrom-fallible`) and `FromStr` to enable
  `str::parse` (`conv-fromstr-parsing`).
- **Never implement `Into`/`TryInto`** (`C-CONV-TRAITS`, `api-from-not-into`) —
  they have blanket impls derived from `From`/`TryFrom`; implement those
  instead and get these for free. Direction matters: `From<u16> for u32`
  (always valid), but `TryFrom<u32> for u16` (may not fit).
- **Accept `impl Into<T>`** for flexible parameters while implementing `From<T>`
  on the concrete type (`api-impl-into`); accept **`impl AsRef<T>`**
  (`C-CONV-TRAITS`, `M-IMPL-ASREF`, `api-impl-asref`) or **`impl AsMut<T>`**
  (`conv-asmut-mutable`) so callers can pass their own types.
- **Accept `impl RangeBounds<>`** where a range is meaningful
  (`M-IMPL-RANGEBOUNDS`, `api-impl-rangebounds`) — it takes every range form,
  as `Vec::drain` does, where two loose integers hide which end is inclusive.
- **Accept `impl 'IO'` ("sans IO")** where feasible (`M-IMPL-IO`,
  `api-sans-io`) — untangles business logic from I/O and gives N×M
  composability. This is for one-shot I/O; a type doing continuous,
  runtime-specific I/O dispatches through a runtime enum instead
  (`M-MOCKABLE-SYSCALLS`).
- **Generic reader/writer functions take `R: Read`/`W: Write` by value**
  (`C-RW-VALUE`) — `std` blanket-impls `Read for &mut R` and `Write for &mut W`,
  so by-value is strictly more flexible: a caller who needs the reader
  afterward passes `&mut f`. Worth a doc note, since this trips up new users.

### 3.3 Type safety

- **Newtypes provide static distinctions** (`C-NEWTYPE`, `api-newtype-safety`,
  `type-newtype-ids`) — `struct Miles(f64)` vs `struct Kilometers(f64)` makes
  a unit mix-up a compile error rather than a Mars Climate Orbiter.
- **Arguments convey meaning through types, not `bool`/`Option`**
  (`C-CUSTOM-TYPE`, `type-no-stringly`) —
  `Widget::new(Small, Round)` over `Widget::new(true, false)`. Custom types also
  leave room to add an `ExtraLarge` variant later. Model a fixed set of
  values as an enum, and parse a string once, at the boundary.
- **Newtypes guard their invariants** (`M-STRONG-TYPES-GUARD`,
  `type-newtype-validated`) — including on the way in from serialized data:
  `#[serde(try_from = "String")]` reuses the one validating constructor;
  **use the proper type family** for the job (`M-STRONG-TYPES`).
- **Parse, don't validate** (`api-parse-dont-validate`) — convert to a type
  that makes invalid states unrepresentable at the boundary, rather than
  re-validating a loosely-typed value at every use.
- **Enums for mutually exclusive states** (`type-enum-states`); `Option<T>` for
  maybe-absent values (`type-option-nullable`); `Result<T, E>` for fallible
  operations (`type-result-fallible`); `!` for functions that never return
  (`type-never-diverge`). Since Rust 1.100 (*checked*) `!` is also usable as
  a type argument and `std::convert::Infallible` is an alias for it, so a
  `Result<T, !>` can be destructured with no `Err` arm.
- **Flag sets use `bitflags`, not enums** (`C-BITFLAG`) — an `enum` expresses
  "exactly one of these"; a set of independent flags is a different shape and
  the `bitflags` crate models it type-safely. Custom enum discriminants remain
  useful for wire-compatible integer serialization.
- **`PhantomData` to express type relationships** with no runtime cost
  (`type-phantom-marker`); **`#[repr(transparent)]`** for newtypes crossing FFI
  (`type-repr-transparent`) — the other fields must be zero-sized with
  alignment 1, and since Rust 1.98 a `repr(C)`, private-field or
  `#[non_exhaustive]` type no longer counts as such.
- **Add trait bounds only where needed**, preferring `where` clauses for
  readability (`type-generic-bounds`).

### 3.4 Construction

- **Constructors are static, inherent methods** (`C-CTOR`) — `Example::new()`.
  `new` is the name for the primary constructor; domain-specific names are fine
  where clearer (`File::open`, `TcpStream::connect`, `UdpSocket::bind`).
  Secondary constructors are conventionally `_with_foo`
  (`Mmap::open_with_offset`).
- **Provide `new()` even when implementing `Default`** (`C-COMMON-TRAITS`,
  `C-CTOR`, `api-default-impl`) — `new` is the Rust convention and users expect
  it; if both exist they must behave identically, with one implemented in terms
  of the other.
- A **`from_`-prefixed conversion constructor** differs from a `From` impl in
  three ways (`C-CTOR`): it may be `unsafe` (`Box::from_raw`); it may take extra
  disambiguating arguments (`u64::from_str_radix`); and it's right when the
  input is "just a bag of bits" whose encoding isn't evident from the type
  (`u64::from_be`, `String::from_utf8`).
- **Builders enable construction of complex values** (`C-BUILDER`,
  `api-builder-pattern`, `M-INIT-BUILDER`) — when construction needs many
  inputs, compound data, optional config, or flavor choices. The builder's own
  constructor takes only what's *required*; config methods return `self` for
  chaining; one or more terminal methods build the `T`. Especially apt when
  building has side effects (spawning a process/task).
  - **Non-consuming builders (preferred)**: config methods take/return
    `&mut self`, terminal method takes `&self` — supports both one-liners and
    incremental/conditional configuration (`std::process::Command`).
  - **Consuming builders**: when the terminal method needs ownership, *all*
    builder methods should take and return owned `self`, keeping one-liners
    working at the cost of re-assignment in complex flows.
  - **Builders validate in the final `.build()`**, returning `Result`
    (`M-BUILD-RESULT`).
  - Mark builder methods **`#[must_use]`** so a never-built builder isn't
    silently dropped (`api-builder-must-use`); more broadly, `#[must_use]` on
    any type/function where ignoring the result is likely a bug
    (`api-must-use`).
- **Complex initialization hierarchies are cascaded** (`M-INIT-CASCADED`) and
  **parameter ordering is consistent** (`M-PARAMETER-CONSISTENCY`) to avoid
  argument mix-ups.
- **Typestate pattern** to encode state-machine invariants in types
  (`api-typestate`).

### 3.5 Predictability and API surface

- **Functions with a clear receiver are methods** (`C-METHOD`) — methods need no
  import, autoborrow, answer "what can I do with a `T`?" in rustdoc, and convey
  ownership via `self`.
- **Prefer regular functions over associated functions** (`M-REGULAR-FN`) — the
  converse of `C-METHOD`, and the more commonly violated direction. Associated
  functions are for *instance creation*, not general-purpose computation:
  regular functions are first-class in Rust and need no type to host them, so
  functionality that doesn't belong to a receiver shouldn't sit in an `impl`
  block.
  ```rust
  impl Database {
      fn new() -> Self {}          // ok — associated fn creates an instance
      fn query(&self) {}           // ok — method with a receiver
      fn check_parameters(p: &str) {}  // not ok — unrelated to Database
  }
  fn check_parameters(p: &str) {}  // as a free function, fine
  ```
- **Essential functionality should be inherent** (`M-ESSENTIAL-FN-INHERENT`) —
  not hidden behind an extension trait the caller must remember to import.
  Extension traits are for adding methods to types you don't own
  (`api-extension-trait`).
- **Functions do not take out-parameters** (`C-NO-OUT`) — return
  `(Bar, Bar)` rather than writing through `&mut Bar`; tuples/structs compile
  efficiently with no heap allocation. The exception is deliberately reusing a
  caller-owned buffer (`Read::read(&mut self, buf: &mut [u8])`).
- **Avoid smart pointers and wrappers in APIs** (`M-AVOID-WRAPPERS`) and
  **don't let abstractions visibly nest** (`M-SIMPLE-ABSTRACTIONS`).
- **Don't leak external types** through your public API (`M-DONT-LEAK-TYPES`,
  `api-dont-leak-types`) — only `std` types carry a permanent stability
  promise; a third-party type is acceptable behind an opt-in feature or when
  it is the ecosystem's shared vocabulary; **items come from their original
  crate** (`M-FOREIGN-REEXPORTS`); **don't glob re-export**
  (`M-NO-GLOB-REEXPORTS`, `api-no-glob-reexports`) — use targeted `pub use`
  (`proj-pub-use-reexport`), since a glob publishes whatever the module gains
  later.
- **Don't define preludes** (`M-NO-PRELUDE`) — though `proj-prelude-module`
  allows one for genuinely large crates.
- **Items are only visible through one path** (`M-SINGLE-ITEM-PATH`).
- **Services are `Clone`** (`M-SERVICES-CLONE`) — typically cheap `Arc`-backed
  clones, so shared services compose.
- **Avoid statics** (`M-AVOID-STATICS`, `api-avoid-statics`) — thread state through construction so
  it stays consistent across crate versions and substitutable in tests.
- **Native escape hatches** (`M-ESCAPE-HATCHES`) — expose the underlying
  primitive for use cases your abstraction doesn't yet cover.

### 3.6 Flexibility

- **Functions expose intermediate results to avoid duplicate work**
  (`C-INTERMEDIATE`) — `Vec::binary_search` returns the insertion index on
  failure, not just a bool; `String::from_utf8` hands back the valid prefix
  length *and* the input bytes; `HashMap::insert` returns the displaced value so
  the caller needn't look it up again.
- **Functions minimize assumptions about parameters via generics** (`C-GENERIC`)
  — `fn foo<I: IntoIterator<Item = i64>>(iter: I)` over `fn foo(c: &[i64])` when
  only iteration is needed. Generics buy reusability, static dispatch/inlining,
  inline layout, inference, and precise types; they cost code size (monomorphization),
  homogeneity, and signature verbosity.
- **Prefer types over generics, generics over `dyn` traits** (`M-DI-HIERARCHY`)
  — default to generics and `impl Trait`; use `dyn Trait` for mixed types
  in one collection, a choice made at runtime, or plug-ins; use an `enum`
  when the set of types is closed (`trait-dyn-vs-generic`). Start concrete
  and add a generic or a trait when a second real use appears
  (`anti-over-abstraction`).

### 3.7 Future-proofing

- **Sealed traits protect against downstream implementations** (`C-SEALED`,
  `api-sealed-trait`) — a private `Sealed` supertrait no downstream crate can
  name means you can add methods (and change undocumented signatures) without a
  breaking change. Document that the trait is sealed. Removing a public method
  or changing its signature is *still* breaking.
  ```rust
  pub trait TheTrait: private::Sealed { /* ... */ }
  mod private { pub trait Sealed {} impl Sealed for usize {} }
  ```
- **Structs have private fields** (`C-STRUCT-PRIVATE`) — a public field pins the
  representation *and* forfeits all invariant enforcement. Public fields suit
  C-spirit passive data only.
- **Newtypes encapsulate implementation details** (`C-NEWTYPE-HIDE`) — wrapping
  `Enumerate<Skip<I>>` in `MyTransformResult<I>` promises less and keeps the
  representation changeable. `impl Trait` in return position is more concise but
  more limited (harder to also promise `Debug`/`Clone`).
- **`#[non_exhaustive]`** on public enums/structs so adding a variant/field
  isn't breaking (`api-non-exhaustive`).
- **Data structures do not duplicate derived trait bounds**
  (`C-STRUCT-BOUNDS`) — `#[derive(Clone, Debug)] struct Good<T>`, never
  `struct Bad<T: Clone + Debug>`. Deriving one more trait later is
  non-breaking; adding a bound to the struct is breaking for every consumer.
  Never bound on `Clone`, `PartialEq`, `PartialOrd`, `Debug`, `Display`,
  `Default`, `Error`, `Serialize`, `Deserialize`, `DeserializeOwned`.
  Legitimate exceptions: the struct references an associated type of the trait,
  the bound is `?Sized`, or a `Drop` impl requires it.

---

## 4. Traits and generics

- **Choose static vs. dynamic dispatch deliberately** (`trait-dyn-vs-generic`,
  `M-DI-HIERARCHY`) — see §3.6.
- **Traits are object-safe if they may be useful as trait objects** (`C-OBJECT`,
  `trait-object-safety`) — decide early. Trait objects can't have generic
  methods and can't use `Self` outside receiver position; exclude a generic
  method from the object with `where Self: Sized` to keep the rest usable:
  ```rust
  trait MyTrait {
      fn object_safe(&self, i: i32);
      fn not_object_safe<T>(&self, t: T) where Self: Sized;
  }
  ```
  Trait objects buy heterogeneity and smaller code; they cost generic methods,
  add vtable indirection, and forbid `Self`. The Rust Reference now calls
  this property *dyn compatibility*. A method that is an `async fn` or
  returns `impl Trait` also breaks it, as does `Sized` as a supertrait.
- **Associated type vs. generic parameter** (`trait-associated-type-vs-generic`)
  — associated type when each impl has exactly one output type; generic
  parameter when one type implements the trait for many inputs.
- **Blanket impls** (`impl<T: Bound> Trait for T`) to give behavior to every
  type meeting a bound (`trait-blanket-impl`). Adding one to an existing
  public trait is a breaking change, because it can overlap impls written
  downstream; ship it with the trait's first release.
- **Respect the orphan rule**; newtype a foreign type to implement a foreign
  trait on it (`trait-coherence-newtype`).
- **Define traits as a few required methods plus defaulted ones**
  (`trait-default-methods`).

---

## 5. Error handling and panics

### 5.1 Error types

- **Error types are meaningful and well-behaved** (`C-GOOD-ERR`): implement
  `std::error::Error`, plus **`Send + Sync + 'static`** — non-`Send` errors
  can't return from `thread::spawn`, non-`Sync` can't cross threads in an `Arc`,
  and `'static` enables `downcast_ref`. `Error + Send + Sync` is also required
  by `std::io::Error::new`. **Never use `()` as an error type**, even with no
  information to carry: no `Error` impl, no `Display`, unhelpful `Debug`, and no
  meaningful `From<()>` for `?`. Use a unit struct with real impls instead.
  Don't implement the deprecated `Error::description()`.
- **`thiserror` for libraries, `anyhow` (or derivatives) for applications**
  (`err-thiserror-lib`, `err-anyhow-app`, `M-APP-ERROR`); define custom types
  for domain failures (`err-custom-type`). Refined by the next rule.
- **Applications that are maintained use structured errors too**
  (`S-STRUCTURED-ERRORS`, refines `err-anyhow-app` and `M-APP-ERROR`).
  `anyhow` suits scripts, prototypes and thin glue. In an application people
  will maintain, define error types with `thiserror` even when no caller
  matches on them, because:
  - the signature lists every way the function can fail, so a review can see
    a variant that should have been handled locally or should not exist;
  - each message is written once, at the type, not at every call site;
  - `?` cannot silently drop context: every variant needs an `#[error(...)]`
    text, and choosing `#[error(transparent)]` is a visible decision, where a
    forgotten `.context()` is not;
  - the error can carry data and derive `Serialize` for structured output.

  The costs are more types, names that can drift from their messages, and
  variants to keep in step with what functions really return. Keep error
  enums narrow and close to the code that produces them.
- **A binary's top-level error decides its exit code**
  (`S-ERROR-EXIT-CODE`) — map outcomes to exit codes in one place, through
  `std::process::Termination` or an explicit match in `main`, and document
  the codes. Distinguish "the check found a problem" from "the tool could not
  run".
- **Errors are canonical structs** (`M-ERRORS-CANONICAL-STRUCTS`) — harmonized
  per domain rather than scattered ad-hoc types.
- **Error messages are lowercase, no trailing punctuation** (`C-GOOD-ERR`,
  `err-lowercase-msg`) — "unexpected end of file", "invalid IP address syntax".

### 5.2 Propagation

- **Use `?`** (`err-question-mark`); **implement `From<E>`** to make it work
  across error types (`err-from-impl`, `M-FROM-ERROR` — canonical conversion is
  `From`, not scattered `map_err`).
- **Add context** with `.context()`/`.with_context()` (`err-context-chain`);
  **preserve source chains** with `#[source]`/`source()` (`err-source-chain`).
- **Return `Result`, don't panic, for recoverable errors**
  (`err-result-over-panic`).
- **Avoid `unwrap()` in production** (`err-no-unwrap-prod`); **`expect()`
  only for bug-indicating invariants**, with a message explaining why it
  can't fire (`err-expect-bugs-only`). User input, I/O, network and database
  failures are returned, not expected. `unwrap()` is acceptable in tests and
  on input known valid at compile time, such as a literal regex.
- **Never silently ignore an error** (`anti-empty-catch`) — handle it,
  propagate it or log it; an intentional discard is explicit and commented.
- **Document error conditions** in an `# Errors` section
  (`doc-errors-section`, `C-FAILURE`).

### 5.3 Panics

- **Panic means "stop the program"** (`M-PANIC-IS-STOP`) — not a mechanism for
  upstream communication or error handling. Legitimate reasons: programming
  errors, const contexts, user-requested, lock poisoning.
- **Detected programming bugs are panics, not errors** (`M-PANIC-ON-BUG`) —
  contract violations and broken invariants panic; inherently fallible
  operations (parsing, I/O) return `Result`.
- **Custom panics have a helpful message** (`M-PANIC-MESSAGE`) stating what
  went wrong, including the relevant values. `expect("reason")` over
  `unwrap()`, so the message says why the value had to be there.
- **Panic continuation is a last resort** (`M-PANIC-CONTINUATION`) — library
  code shouldn't `catch_unwind` and carry on; a server may use it per-request
  but should still restart after a handler panic.
- **Document panics** in a `# Panics` section (`doc-panics-section`,
  `C-FAILURE`) — including for trait methods whose impls are allowed to panic.
  Don't document every conceivable panic (e.g. a caller's `Display` impl
  panicking), but err toward more.

### 5.4 Destructors

- **Destructors never fail** (`C-DTOR-FAIL`) — a failing destructor during
  unwinding aborts the process. Provide a separate `close()` returning `Result`;
  if it wasn't called, `Drop` does the teardown and ignores or logs errors.
- **Destructors that may block have alternatives** (`C-DTOR-BLOCK`) — blocking
  in `Drop` makes debugging much harder; offer an explicit path to infallible,
  non-blocking teardown.

### 5.5 Argument validation

- **Functions validate their arguments** (`C-VALIDATE`). Rust APIs deliberately
  do *not* follow the robustness principle ("be liberal in what you accept") —
  enforce validity whenever practical, by these mechanisms **in order of
  preference**:
  1. **Static enforcement** — choose an argument type that rules out bad input:
     `fn foo(a: Ascii)` over `fn foo(a: u8)`. Costs are pushed to the boundary
     where the value is first constructed, and bugs are caught at compile time.
     Some properties are simply impossible to express in types, hence the
     fallbacks.
  2. **Dynamic enforcement** — validate as the input is processed (or up
     front). Easier to write, but costs runtime overhead, delays bug detection,
     and introduces failure cases (`panic!` or `Result`/`Option`) that callers
     must then handle.
  3. **`debug_assert!`** — dynamic enforcement that compiles out of release
     builds, for checks too expensive to pay for in production.
  4. **Dynamic enforcement with an opt-out** — a checked function plus an
     `unsafe` sibling suffixed `_unchecked` (or in a `raw` submodule), used
     judiciously where performance demands skipping the check *and* the caller
     can guarantee validity. See §1.2's `get`/`get_unchecked` shape.

---

## 6. `unsafe` and soundness

- **`unsafe` needs a reason and should be avoided** (`M-UNSAFE`, `C-*` n/a) —
  valid reasons are novel abstractions, measured performance needs, and FFI.
  **No ad-hoc `unsafe`** to shorten code, bypass bounds checks, or circumvent
  lifetimes. Novel abstractions must be minimal, testable, hardened against
  adversarial code, documented, and pass Miri; performance uses require
  benchmarks, reasoning, and Miri.
- **All code must be sound** (`M-UNSOUND`, `unsafe-sound-abstractions`) — seemingly-safe code that can
  produce UB is *never permissible*, no exceptions. If you can't safely
  encapsulate it, expose an `unsafe fn` with documented obligations instead.
- **`unsafe` implies undefined behavior** (`M-UNSAFE-IMPLIES-UB`,
  `unsafe-sound-abstractions`) — mark functions/traits `unsafe` only when
  misuse risks UB, not merely because they're dangerous in some other sense.
  Soundness is judged at the module boundary: a safe method may rely on an
  invariant its module's constructor establishes, if the field is private.
- **`// SAFETY:` on every `unsafe` block, `# Safety` on every `unsafe fn`**
  (`unsafe-safety-comment`, `doc-safety-section`, `C-FAILURE`) — the `# Safety`
  section explains every invariant the caller must uphold.
- **Keep `unsafe` blocks minimal** (`unsafe-minimize-scope`) — mark only the
  operation requiring unsafety. In the 2024 edition each unsafe operation
  inside an `unsafe fn` needs its own block; the `unsafe_op_in_unsafe_fn`
  lint warns by default there.
- **Rust 2024 forms**: `unsafe extern { }` blocks with each item annotated
  `safe`/`unsafe` (`unsafe-extern-block`); `#[unsafe(no_mangle)]`,
  `#[unsafe(export_name = ...)]`, `#[unsafe(link_section = ...)]`
  (`unsafe-no-mangle-unsafe`).
- **`MaybeUninit<T>` for uninitialized memory** — never `mem::uninitialized()`
  or `mem::zeroed()` for types with validity invariants (`unsafe-maybeuninit`).
- **Run `cargo miri test` in CI** for every crate containing `unsafe`
  (`unsafe-miri-ci`).

---

## 7. FFI

- **Business logic belongs in core crates; FFI only translates**
  (`M-FFI-TRANSLATES`) — core stays idiomatic, safe, and testable, free of FFI
  concerns; never compromise ownership models or signatures to accommodate
  interop.
- **FFI crate naming** (`M-FFI-NAMING`): `-sys` suffix for crates importing an
  existing C-style library; `-ffi` suffix for crates exporting C-style items to
  external callers.
- **Native `-sys` crates compile without dependencies** (`M-SYS-CRATES`) and
  **libraries work out of the box** (`M-OOBE`).
- **A `-sys` crate builds with `cargo build` and nothing else**
  (`S-FFI-BUILD`, makes `M-SYS-CRATES` and `M-OOBE` concrete):
  - `build.rs` uses only `cc` to compile and, optionally, `bindgen` to
    generate bindings. No CMake, autotools or other external build system,
    and no `pkg-config` unless linking a system copy is the point;
  - the C or C++ sources are vendored as a git submodule at a pinned commit,
    and `build.rs` compiles the few files needed and links them;
  - generated bindings are checked in, so the FFI surface is reviewed in a
    diff and a normal build needs no `libclang`;
  - two additive features choose the alternatives: `vendored` (build the
    bundled sources, against linking a system library) and `bindgen`
    (regenerate the bindings);
  - enable `cc`'s `parallel` feature.
- **Isolate DLL state between FFI libraries** (`M-ISOLATE-DLL-STATE`) — only
  share "portable" state across Rust-DLL boundaries: `#[repr(C)]`, no
  static/thread-local interaction, no `TypeId` use, no references to
  non-portable data. Never transfer `String`/`Vec`/`Box`, types relying on
  library statics (tokio, log), non-`#[repr(C)]` structs, or `TypeId`-dependent
  structures.
- **`#[repr(transparent)]` for newtypes in FFI contexts**
  (`type-repr-transparent`).
- Treat foreign C as **non-reentrant unless proven otherwise** — fence global
  state behind a lock and document it.

---

## 8. Memory, allocation, and collections

### 8.1 Allocation discipline

- **Zero-copy patterns** with slices and `Bytes` (`mem-zero-copy`) — borrow
  rather than `to_vec()` unless ownership is genuinely needed.
- **`with_capacity()` when the size is known** (`mem-with-capacity`,
  `M-INITIAL-CAPACITY`) — each reallocation copies every existing element.
  Applies to `Vec`, `String`, `HashMap`, `HashSet`, `VecDeque`; `reserve`,
  `reserve_exact` to extend. `collect()` already uses `size_hint`. Skip it for
  small or rarely-grown collections.
- **Reuse allocations** (`M-MEM-REUSE`, `mem-reuse-collections`) — design APIs
  so callers can own and reuse buffers (`db.get_in(id, &mut value)` over
  `db.get(id)`), with `.clear()` as the canonical reset. For deeply nested
  libraries, pass or embed an arena (`mem-arena-allocator`).
- **`clone_from()`** to reuse the destination's allocation when repeatedly
  cloning (`mem-clone-from`); **`mem::take`/`mem::replace`** to move out of a
  `&mut` without cloning (`mem-take-replace`).
- **`Box<[T]>`/`Arc<str>` for immutable owned sequences** (`M-BOX-DST`,
  `mem-boxed-slice`) — when frequently instantiated, never resized, and not
  user-visible, the capacity field and slack buy nothing.
- **`shrink_to_fit()` after building** large, long-lived collections whose exact
  size wasn't known up front (`M-SHRINK-TO-FIT`, `mem-shrink-to-fit`) —
  once, at the end, since it may reallocate.
- **A per-collection allocator through the `Allocator` trait**
  (`mem-allocator-api`) — `Vec::new_in` and `Box::new_in` are stable since
  Rust 1.100 (*checked*), so one collection can use an arena or a counting
  allocator without replacing the global one. The allocator is part of the
  type: a function taking `Vec<T>` accepts only the global one. Implementing
  the trait is `unsafe` and hard; wrap `Global` or `System` where possible.
- **Avoid `format!()`** where a literal works (`mem-avoid-format`) or where you
  can `write!()` into an existing buffer (`mem-write-over-format`), above all
  in loops and hot paths.
- **Right-sized integers** (`mem-smaller-integers`); **box large enum variants**
  so the enum isn't sized by its largest case (`mem-box-large-variant`);
  **static assertions to guard type size** (`mem-assert-type-size`).
- **`SmallVec`** for usually-small collections (`mem-smallvec`), **`ArrayVec<T,
  N>`** for fixed capacity that never heap-allocates (`mem-arrayvec`),
  **`ThinVec<T>`** for minimal-overhead nullable collections (`mem-thinvec`),
  **compact string types** for memory-constrained storage (`mem-compact-string`).
- **Know and control drop order** (`mem-drop-order`) — struct fields drop
  top-to-bottom, locals in reverse declaration order. `std::mem::DropGuard`
  (since Rust 1.100, *checked*) runs a closure on a value when dropped,
  including during unwinding, without a new type; `dismiss` returns the value
  and skips the closure.
- **Avoid needless indirection in hot type hierarchies** (`M-AVOID-INDIRECTION`)
  — lift cacheable fields up for better cache utilization.
- **Find the allocation sites before changing types** (`S-ALLOC-MEASURE`,
  refines `mem-with-capacity`, `mem-smallvec`) — when `malloc` and `free` are
  hot in a CPU profile, DHAT names the sites and their rates. At a hot site,
  record the length distribution first: many short collections and a few long
  ones want different fixes. `SmallVec` lowers the allocation rate but is not
  guaranteed faster: every operation checks where the elements live, and with
  a large `N` or `T` the value is bigger than a `Vec` and slower to move.
- **Guard a hot path's allocations with a test** (`S-ALLOC-REGRESSION`) —
  `dhat-rs` heap usage testing asserts how many blocks and bytes a piece of
  code allocates, so an added allocation fails a test, not a later profile.
- **`Cow<'static, str>` for a collection that mixes literals and built
  strings** (`S-COW-MIXED`, extends `own-cow-conditional`) — a `Vec<String>`
  of messages allocates for every literal pushed into it. The same holds for
  `&[T]`/`Vec<T>` and `&Path`/`PathBuf`.
- **`Rc`/`Arc` only for values that are shared** (`S-RC-SHARED`) — for a
  value that rarely has a second owner they add a heap allocation it would
  not otherwise need. `Rc::make_mut` and `Arc::make_mut` give clone-on-write:
  they clone only when another owner exists.
- **Know a hot type's size and layout** (`S-TYPE-SIZE`, extends
  `mem-assert-type-size`, `mem-box-large-variant`) — a value over 128 bytes
  is copied with a `memcpy` call, not inline code; if `memcpy` is hot, DHAT's
  copy profiling names the types. `-Zprint-type-sizes` on nightly, or
  `top-type-sizes`, prints every field, variant and padding byte. Boxing an
  outsized variant pays when that variant is rare. Put the size assertion
  under `#[cfg(target_arch = "...")]`, because sizes differ by platform. Do
  not reorder fields by hand: the compiler already does, except under
  `#[repr(C)]`.

### 8.2 Collections

- **Sequences**: default to `Vec`; `VecDeque` for queue/deque behavior; avoid
  `LinkedList` (`coll-seq-choice`).
- **Maps**: `HashMap` (fast, unordered), `BTreeMap` (sorted/range queries),
  `IndexMap` (insertion order) (`coll-map-choice`).
- **Sets** for membership/dedup, not linear `Vec::contains`
  (`coll-set-membership`).
- **`BinaryHeap`** for priority queues / repeated max-extraction
  (`coll-binaryheap`). A heap, `sort`, `BTreeMap` and `Iterator::max` assume
  `Ord`, `PartialOrd` and `Eq` agree: derive them together, or write
  `PartialOrd` as `Some(self.cmp(other))`.
- **Fast hashers** (`foldhash`, `ahash`, `FxHashMap`) for trusted internal keys
  where DoS resistance isn't needed (`M-FAST-HASHER`, `perf-ahash`) — never for
  maps keyed by untrusted input.
- **Entry API** for insert-or-update (`perf-entry-api`); **`extend()`** for
  batch insertion (`perf-extend-batch`); **`drain()`** to reuse allocations
  (`perf-drain-reuse`); **`collect_into`** to reuse a container
  (`perf-collect-into`).
- **Pick the `Vec` operation by its cost** (`S-VEC-OPS`) — `swap_remove` is
  O(1) where order does not matter, against O(n) for `remove`; `retain`
  removes many elements in one pass, and exists on `String`, `HashMap` and
  `HashSet` too; `vec![0; n]` is the way to get a zero-filled vector, as fast
  as or faster than `resize`, `extend` or anything `unsafe`.
- **Change the hasher only when hashing is hot, and try more than one**
  (`S-HASHER-MEASURED`, refines `M-FAST-HASHER`, `perf-ahash`) — the default
  is slow for short keys such as integers, and the alternatives differ by
  workload: in rustc, moving from `fnv` to `fxhash` gained up to 6%, moving on
  to `ahash` lost 1–4%, and returning to the default lost 4–84%. Keys that
  are already random integers need no hashing at all (`nohash_hasher`).

---

## 9. Concurrency and async

### 9.1 Threads

- **`std::thread::scope`** to borrow stack data across threads
  (`conc-scoped-threads`) — stable since 1.63, joins all children on exit (even
  on panic), so no `Arc`/clone/`'static` needed for bounded parallel work. A
  panicking child causes the scope itself to panic after joining the rest.
- **rayon `par_iter()`** for CPU-bound data parallelism over collections
  (`conc-rayon-par-iter`).
- **Weakest correct atomic `Ordering`** for every atomic operation
  (`conc-atomic-ordering`) — not a reflexive `SeqCst`. Watch for false sharing
  on counters many threads touch in a tight loop; prefer per-thread
  accumulation or cache-line padding. `update` and `try_update` on the
  atomic types (since Rust 1.95, *checked*) run a closure in a
  compare-exchange loop; `fetch_update` is deprecated since 1.99.
- **`thread_local!` with `Cell`/`RefCell`** over `static mut`
  (`conc-thread-local`).
- **Measure before replacing the standard locks** (`S-LOCK-STD-FIRST`) —
  `parking_lot`'s `Mutex`, `RwLock`, `Condvar` and `Once` used to be reliably
  smaller and faster than the standard library's. The standard ones have
  improved greatly on some platforms, and the two APIs are similar but not
  identical.
- **Values locked together live under one lock** (`S-WRAPPER-GROUP`) —
  `Arc<Mutex<(A, B)>>` over two `Arc<Mutex<_>>` fields when the two are
  normally used together; the same for `RefCell`. Each wrapper costs on every
  access. Whether it helps depends on the access pattern.
- **Shared-memory concurrency is checked by a tool built for it**
  (`S-CONCURRENCY-CHECKED`, extends `test-loom-concurrency`) — `loom`
  explores every interleaving of a small test under the C11 memory model;
  `shuttle` schedules randomly, replays failures deterministically and scales
  to larger tests, without being exhaustive. Kani does not cover concurrency:
  it marks `await` and data races unsupported. Lock-free code and hand-written
  synchronization need one of the first two whatever else is run.

### 9.2 Async

- **CPU-bound work off the async runtime**: `spawn_blocking`
  (`async-spawn-blocking`) or a dedicated pool — never run CPU-heavy or
  blocking-syscall work directly on an async task, and never call a blocking
  channel/mutex from an `async fn` meant to yield (bridge with
  `tokio::sync::oneshot`/`mpsc`).
- **The rule is about sharing a runtime, not about Tokio** (`S-CPU-RUNTIME`,
  refines `async-spawn-blocking`). What must not happen is CPU-heavy work on
  the *same* runtime that serves latency-sensitive tasks such as request
  handling and health checks. A second, dedicated Tokio runtime for CPU-heavy
  work is a sound choice when that work also does I/O, and avoids straddling
  async and a separate thread pool; `rayon` remains right for pure
  computation. On the CPU runtime, amortize per-task overhead by processing
  batches, and still yield (`M-YIELD-POINTS`).
- **Bridging async and blocking code needs a channel made for both**
  (`S-CHANNEL-BRIDGE`) — a blocking channel stalls an executor thread and an
  async-only one cannot be used from a plain thread. `tokio::sync::mpsc` with
  `blocking_send`/`blocking_recv` covers the common case. `crossfire` offers
  lock-free channels usable from both sides where a profile shows the channel
  is the bottleneck. Measure before choosing it, and hold any lock-free
  component to `S-CONCURRENCY-CHECKED`.
- **Never hold `Mutex`/`RwLock` across `.await`** (`async-no-lock-await`) —
  take what you need, drop the guard, do the async work, then lock briefly to
  write back. A `std::sync` guard is also `!Send`, so the future cannot be
  spawned on a multi-threaded runtime. Use `std::sync::Mutex` for work that
  does not span an await; `tokio::sync::Mutex` only when the lock must, which
  usually signals a design to revisit.
- **Clone the `Arc` handle, not its contents** (`async-clone-before-await`) —
  a spawned task must own what it uses, and `Arc::clone` gives it that for
  the cost of a count. An owned `Arc<T>` already lives across every await, so
  copying the data out first only adds work. Whether a future is `Send`
  depends on what it holds across an await, not on cloning: a cloned `Rc` is
  still `!Send`. Copy the contents only when a snapshot is what you want.
  *This reverses the earlier upstream advice, which this guide had repeated.*
- **Long-running tasks have yield points** (`M-YIELD-POINTS`,
  `async-yield-points`) —
  `yield_now().await`, targeting ~10–100µs of CPU-bound work between yields.
  Work that takes milliseconds goes to a blocking thread instead.
- **Hot `async fn`s reduce future size** (`M-ASYNC-STACK-SIZE`,
  `async-future-size`) — track future
  sizes, shrink types held across `.await`, consider returning `impl Future`
  so large arguments don't inflate the state machine.
- **Channels by shape**: bounded `mpsc` for backpressured queues
  (`async-bounded-channel`, `async-mpsc-queue`), `oneshot` for
  request/response (`async-oneshot-response`), `broadcast` for pub/sub where
  every subscriber sees everything (`async-broadcast-pubsub`), `watch` for
  latest-value sharing (`async-watch-latest`).
- **Combinators**: `join!`/`try_join!` for independent concurrent futures
  (`async-join-parallel`, `async-try-join`); `select!` to race, with every
  branch cancel-safe (`async-select-racing`, `async-cancel-safety`); `JoinSet`
  for dynamic task collections (`async-joinset-structured`);
  `CancellationToken` for graceful shutdown (`async-cancellation-token`).
- **Native `async fn` in traits** (stable 1.75) over the `async_trait` macro
  (`async-fn-in-trait`), with two limits. Such a trait is not dyn-compatible:
  for `dyn Trait` keep `#[async_trait]` or write a boxed-future adapter
  trait. Its futures are not known to be `Send`: write the method as
  `-> impl Future<Output = T> + Send`, or use `trait-variant` to generate a
  `Send` variant. `trait-variant` does not make a trait dyn-compatible;
  *upstream said it did, and has corrected that.* **Functions are `async`
  rather than returning a
  `Future`** (`M-ASYNC-FN`); **`AsyncFn`/`AsyncFnMut`/`AsyncFnOnce` bounds**
  over `F: Fn() -> Fut, Fut: Future` (`async-async-fn-bounds`).
- **`tokio::fs`, not `std::fs`, in async code** (`async-tokio-fs`); **configure
  the runtime for the workload** (`async-tokio-runtime`).
- **I/O and syscalls are mockable** (`M-MOCKABLE-SYSCALLS`, `test-mock-traits`)
  — put them behind a trait so hard-to-evoke edge cases are testable.

### 9.3 Throughput

- **Optimize for throughput, avoid empty cycles** (`M-THROUGHPUT`) — measure
  "items per CPU cycle", not single-item latency. Partition work into chunks,
  let threads handle slices independently, sleep when idle, design batch APIs.
  Don't hot-spin for items, don't process individually where batching is
  possible, don't use work stealing merely for balance. Share state only when
  sharing costs less than recomputing.

---

## 10. Language-feature idioms

### 10.1 Numeric

- **Avoid `as` for narrowing** — `From` for widening, `TryFrom` for narrowing
  (`num-cast-try-from`).
- **Handle overflow explicitly**: `checked_`/`saturating_`/`wrapping_`/
  `overflowing_` (`num-overflow-explicit`); bound with `clamp`/saturating
  arithmetic (`num-saturating-clamp`). `clamp` panics when `min > max`, in
  release builds too, and the float versions panic when a bound is `NaN`
  (*checked*): validate bounds that come from input.
- **`NonZero*`** to forbid zero and unlock the niche optimization
  (`num-nonzero`); `NonZero<T>` is the generic form.
- **Never compare floats with `==`** — use a tolerance, `total_cmp` for
  ordering (`num-float-compare`).

### 10.2 Const and compile time

- **`const fn`** where a function can run at compile time (`const-fn`);
  **inline `const { }`** blocks for compile-time evaluation/assertions
  (`const-block`); **const generics** `<const N: usize>` to parameterize over
  values (`const-generics`); **`const` for an inlined value, `static` for a
  single addressed instance** (`const-vs-static`).

### 10.3 Closures

- **Capture only what you use** — lean on edition-2021 disjoint captures
  (`closure-disjoint-capture`). A `move` closure is disjoint too; it takes
  the whole variable only when it uses it whole or reaches it through a
  reference.
- **Least restrictive `Fn` bound** a callback needs, `FnOnce` ⊇ `FnMut` ⊇ `Fn`
  (`closure-fn-trait-bounds`).
- **Return `impl Fn`/`FnMut`/`FnOnce`**, not `Box<dyn Fn>`
  (`closure-impl-fn-return`); accept `impl Fn` for hot callbacks, `&dyn Fn`/
  `Box<dyn Fn>` to cut code size or store them (`closure-static-vs-dyn`).
- **`move` for closures outliving the scope**; clone before `move` to keep the
  original (`closure-move-capture`).

### 10.4 Pattern matching

- **`let ... else`** for early-return extraction (`pat-let-else`);
  **`matches!()`** for boolean pattern tests (`pat-matches-macro`); **`if let`
  chains** to combine bindings and conditions (`pat-if-let-chains`), also as
  a `match` arm guard since Rust 1.95 (*checked*), where it does not count
  toward exhaustiveness; **`@`
  bindings** to capture while matching (`pat-at-bindings`).
- **Match owned enums exhaustively** — avoid a catch-all `_` that hides new
  variants (`pat-exhaustive-enum`).

---

## 11. Serde

- A type that plays the role of a **data structure** implements
  `Serialize`/`Deserialize` (`C-SERDE`) — the test is whether someone would
  reasonably read it from JSON or send it over IPC (`LinkedHashMap`, `IpAddr`
  qualify; a compile-time marker like `LittleEndian`, which can never exist at
  runtime, does not).
- **Gate Serde behind a Cargo feature** in library crates so downstream users
  don't pay to compile it (`C-SERDE`, `api-serde-optional`) — and name the
  feature exactly **`serde`**, never `serde_impls`/`serde_serialization`:
  ```toml
  [dependencies]
  serde = { version = "1.0", optional = true, features = ["derive"] }
  ```
  ```rust
  #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
  pub struct T { /* ... */ }
  ```
- **`#[serde(rename_all = ...)]`** to match external naming
  (`serde-rename-all`); **`#[serde(default)]`** for optional/backward-compatible
  fields (`serde-default-compat`); **`skip_serializing_if`** to omit empty
  fields (`serde-skip-empty`).
- **`#[serde(deny_unknown_fields)]`** to reject unexpected keys
  (`serde-deny-unknown-fields`) — weigh against forward compatibility when you
  don't control the producer.
- **Choose enum tagging deliberately**: externally, internally, adjacently
  tagged, or untagged (`serde-enum-representation`); **`#[serde(flatten)]`** to
  inline structs or capture extra keys (`serde-flatten`); **`with`/
  `serialize_with`/`deserialize_with`** for fields that don't map directly
  (`serde-custom-with`).
- **`#[serde(try_from = "Raw")]`** to validate during deserialization
  (`serde-try-from-validate`) — "parse, don't validate" at the wire boundary.

---

## 12. Macros

- **Macros are a last resort** (`M-MACRO-LAST-RESORT`,
  `macro-prefer-functions`) — only when a function or generic can't express it.
- **Prefer "macros by example" (`macro_rules!`) over proc macros**
  (`M-EXAMPLE-OVER-PROC`) — easier inspection, faster compilation.
- **Input syntax is evocative of the output** (`C-EVOCATIVE`) — mirror the
  keywords and punctuation the expansion produces. If it declares a struct, use
  the literal `struct` keyword; if it declares constants, terminate them with
  semicolons like real `const` items, not commas.
- **Item macros compose well with attributes** (`C-MACRO-ATTR`) — a macro
  emitting several items must let attributes (`#[cfg]`, `#[derive]`) attach to
  any one of them individually.
- **Item macros work anywhere items are allowed** (`C-ANYWHERE`) — module scope
  *and* function scope; test both. A macro relying on `super::` paths commonly
  works at module scope and breaks inside a function.
- **Item macros support visibility specifiers** (`C-MACRO-VIS`) — private by
  default, public when `pub` is given, exactly like hand-written items.
- **Type fragments are flexible** (`C-MACRO-TY`) — a `$t:ty` must accept
  primitives (`u8`, `&str`), relative paths (`m::Data`), absolute paths
  (`::base::Data`), `super::`-relative paths, and generics (`Vec<String>`). The
  classic bug: works with primitives and absolute paths, fails on a plain local
  type name.
- **Macros don't lie about signatures** (`M-MACROS-DONT-LIE`) — clarity for
  humans and LLMs.
- **Hygiene**: rely on `macro_rules!` hygiene and `$crate` for paths to your own
  items (`macro-rules-hygiene`); export with `#[macro_export]` and a clean
  import path (`macro-export-crate-path`); hide helpers behind
  `#[doc(hidden)] pub mod __private` (`macro-private-helpers`,
  `M-MACRO-HELPERS`); capture with precise fragment specifiers, not raw `:tt`
  (`macro-fragment-specifiers`) — in the 2024 edition `:expr` also matches
  `const { }` blocks and `_`, and `:expr_2021` keeps the old meaning; macros
  assume the main crate unless designed otherwise (`M-MACRO-MAIN-CRATE`).
- **`cfg_select!` to choose one compile-time branch** (`macro-cfg-select`) —
  in `std` since Rust 1.95 (*checked*), in place of the `cfg-if` crate or a
  `#[cfg]` paired with a hand-written `#[cfg(not(...))]`. The first true
  predicate wins and `_` is the fallback.
- **Proc macros**: dedicated `proc-macro = true` crate, re-exported from the
  facade, with its own tests (`macro-proc-two-crate`, `M-PROC-IMPL`); build with
  `syn`/`quote`/`proc-macro2` (`macro-proc-syn-quote`); report errors as spanned
  compile errors, never by panicking (`macro-proc-error-spans`); don't produce
  implied or hidden items (`M-PROC-IMPLIED-ITEMS`).
- **Pin a companion proc-macro crate to the exact version** with `=x.y.z`
  (`M-MACRO-VERSION-PIN`, `macro-pin-impl-crate`) and publish the two
  together. Generated code calls into the crate that re-exports the macro, so
  a version mismatch fails inside macro output. Not for macro libraries used
  on their own.

---

## 13. Observability

- **`tracing` over `println!`/bare `log`** (`obs-tracing-over-log`,
  `M-LOG-NOT-PRINT`) — production code uses telemetry, not printing.
- **Structured key-value fields**, not values interpolated into the message
  (`obs-structured-fields`, `M-LOG-STRUCTURED`) — use message templates
  (messagetemplates.org) and defer formatting to view time; this is what makes
  filtering cheap and effective.
- **Hierarchical event names**: `component.operation.state` (`M-LOG-STRUCTURED`);
  follow OpenTelemetry semantic conventions for common attributes.
- **Spans for context**: `#[tracing::instrument]` on async tasks/requests
  (`obs-instrument-spans`).
- **Meaningful levels, filtered via `EnvFilter`/`RUST_LOG`**
  (`obs-levels-filter`).
- **Libraries emit through the facade and never install a subscriber**
  (`obs-library-facade`).
- **Log an error once, with its full source chain** (`obs-error-chain`) —
  `{:#}` on an `anyhow::Error` prints the chain. `?err` prints the chain only
  for `anyhow`; for most other error types it shows the outer error alone, so
  walk `source()`.
- **Never log secrets or PII** — redact or skip (`obs-no-sensitive-data`,
  `M-LOG-STRUCTURED`).
- **Telemetry doesn't tank performance** (`M-LOG-OVERHEAD`,
  `obs-log-overhead`) — hot loops should
  avoid telemetry; if unavoidable, keep events lightweight and allocation-free.
- **Disabled logging costs nothing, including its inputs** (`S-LOG-COST`,
  extends `M-LOG-OVERHEAD`) — the slow part is often the code that gathers
  data for a log line, and it must not run when the line is off. A hot
  `assert!` that is not needed for safety can be a `debug_assert!`.

---

## 14. Performance

- **Identify, profile, optimize the hot path early** (`M-HOTPATH`) — decide
  early whether the crate is performance-critical, build benchmarks around hot
  paths, profile regularly with CPU *and* allocation insight, document sensitive
  areas. On Windows, set `debug = 1` in `[profile.bench]` for symbols.
- **Profile before optimizing** (`perf-profile-first`) — under a realistic
  workload, then change only the measured hot spot and measure again.
- **Optimize in this order** (`S-PERF-ORDER`) — only hot code is worth it,
  because optimized code is harder to write and read. The largest gains
  usually come from the algorithm or the data structure, not from low-level
  changes. Remove needless work before adding clever work: compute lazily,
  check the common simple case first, special-case collections of 0, 1 or 2
  elements where small sizes dominate, put a small cache in front of lookups
  with high locality. For a hot function there are two moves: make it faster,
  or call it less.
- **Optimized code says why it has its shape** (`S-PERF-COMMENT`) — a comment
  that cites the measurement, such as "99% of the time this vector has 0 or 1
  elements, so handle those first".
- **Pick the profiler by the question** (`S-PROFILE-TOOLS`):
  - where CPU time goes: `samply` (macOS, Linux, Windows), `perf` (Linux),
    Instruments (macOS), or `cargo flamegraph`;
  - a profile from inside a running service, on demand: `pprof-rs`, which
    samples in-process and writes a flamegraph or a pprof protobuf;
  - instruction counts and cache behaviour with low variance: Cachegrind and
    Callgrind;
  - where allocations come from and peak memory: DHAT, or `dhat-rs` on
    platforms without Valgrind; `heaptrack` and `bytehound` on Linux.
- **Profile a release build with line tables** (`S-PROFILE-DEBUG-INFO`) —
  set `debug = "line-tables-only"` in the profile being measured, or frames
  cannot be attributed to source lines. Do it in a dedicated profiling
  profile when the shipped binary is stripped (`S-STRIP-RELEASE`). Standard
  library frames stay opaque unless the standard library is rebuilt.
- **Benchmark with `criterion`** (`test-criterion-bench`) and **`black_box`** so
  the compiler can't elide the measured work (`perf-black-box-bench`) —
  import it from `std::hint`; `criterion::black_box` is deprecated.
- **A benchmark is an experiment and is easy to get wrong** (`S-BENCH-VALID`):
  - measure workloads that represent real use; microbenchmarks in moderation;
  - compare against a recorded baseline from the same machine and toolchain,
    and report variance, not one number;
  - wall time is what users feel and is noisy: small changes in memory layout
    alone move it. Instruction or cycle counts vary less and suit regression
    gates;
  - fix the environment (toolchain, flags, CPU governor, inputs) and record
    it with the result.
- **Release profile**: LTO (`opt-lto-release`), `codegen-units = 1`
  (`opt-codegen-units`), tuned settings generally (`perf-release-profile`).
  Do not turn incremental compilation on in CI, and do not read intermediate
  files out of `target/`: its layout is not a stable interface. Ask Cargo
  with `--message-format=json`.
- **Choose fat or thin LTO by build cost** (`S-LTO-BY-SIZE`, refines
  `opt-lto-release`) — `lto = "fat"` gives the smallest, fastest binary and
  costs the most link time; `lto = "thin"` gets most of the benefit in less.
  Use fat while the extra time is seconds and thin once it is minutes.
  Measured on a two-crate CLI: default release 1,602 KB in 9 s; thin with one
  codegen unit 1,272 KB in 11 s; fat with one codegen unit 1,174 KB in 14 s.
- **Strip the shipped binary** (`S-STRIP-RELEASE`) — `strip = true` in the
  release profile. On the same CLI it took fat LTO from 1,174 KB to 976 KB.
  Keep symbols in a separate profile for profiling and crash analysis.
- **Line tables only in the dev profile** (`S-DEV-DEBUG`) —
  `debug = "line-tables-only"` keeps file and line in backtraces and drops
  variable-level debug info, for less to generate and a smaller target
  directory. A debugger can step but cannot inspect locals; switch back when
  you need one.
- **Change build settings one at a time, and benchmark each**
  (`S-BUILD-MEASURED`) — most settings trade compile time, speed, size and
  debuggability against each other, and the effect depends on the program.
  Cargo reads profile settings only from the workspace root's `Cargo.toml`;
  those in a dependency are ignored. `cargo-wizard` proposes a configuration
  for a stated goal.
- **`panic = "abort"` when nothing depends on unwinding** (`S-PANIC-ABORT`) —
  a program that never uses `catch_unwind` can abort on panic for a smaller
  and possibly slightly faster binary; it still prints a backtrace.
  Destructors do not run on the way out.
- **`opt-level = "s"` or `"z"` when size matters more than speed**
  (`S-OPT-SIZE`) — `"z"` is the more aggressive; `"s"` allows a little more
  inlining and keeps loop vectorization. Either may cost speed.
- **A profile between dev and release** (`S-CUSTOM-PROFILE`) — a custom Cargo
  profile, for when dev builds run too slowly and release builds take too
  long to make for everyday work.
- **Use the fastest linker the platform offers** (`S-FAST-LINKER`) — the one
  build setting with no trade-off, since linking dominates a rebuild after a
  small change. `lld` is the default on Linux from Rust 1.90; `mold`, and the
  less mature `wild`, are faster still on Linux. macOS needs nothing: its
  system linker is fast.
- **`target-cpu`**: applications target the highest viable value
  (`M-TARGET-CPU`, `opt-target-cpu`) — note this makes binaries
  non-portable across microarchitectures.
- **`mimalloc` for applications** (`M-MIMALLOC-APPS`) — significant performance
  at no cost.
- **An alternative allocator is a measured choice** (`S-ALLOCATOR-MEASURED`,
  `mem-global-allocator`, refines `M-MIMALLOC-APPS`) — only a binary chooses
  the global allocator, never a library; the gain depends on the program and on how
  good the platform's own allocator is, and can be large in speed and in
  memory. It is not free: binary size and compile time usually rise.
  `tikv-jemallocator` is the other common choice, on Linux and macOS.
- **PGO** (`opt-pgo-profile`) and **portable SIMD** (`opt-simd-portable`) for
  paths still bottlenecked after the above. Sample-based PGO
  (`-Cprofile-sample-use`, stable since Rust 1.100) takes a profile from
  `perf` on an ordinary binary and is not interchangeable with an
  instrumented profile. `std::simd` is still nightly-only. The `algebraic_*`
  float methods (since Rust 1.98, *checked*) permit the reordering that lets
  a float reduction vectorize.
- **`cargo-pgo` for profile-guided builds** (`S-PGO-TOOLING`, extends
  `opt-pgo-profile`) — it drives PGO, and BOLT, which is similar. Gains of
  10% or more are reported. A binary that users build with `cargo install`
  cannot use it.
- **Inlining**: `#[inline]` for small hot functions (`opt-inline-small`);
  `#[inline(always)]` sparingly and only when profiling proves it
  (`opt-inline-always-rare`); `#[inline(never)]`/`#[cold]` for error and rare
  paths (`opt-inline-never-cold`).
- **Measure again after adding an inline attribute** (`S-INLINE-MEASURED`,
  refines `opt-inline-small`, `opt-inline-always-rare`) — the effect is
  unpredictable: a neighbouring function may stop being inlined, the code may
  get slower, and cross-crate inlining adds compile time. Inlining is not
  transitive, so `f` and the `g` it calls each need the attribute. For a
  large function with one hot call site, write an `#[inline(always)]` version
  for that site and an `#[inline(never)]` wrapper for the rest. Cachegrind
  shows whether a function was inlined.
- **Look at the machine code of small, very hot code** (`S-ASM-CHECK`) —
  `cargo-show-asm` on a project, Compiler Explorer on a snippet. It is the
  only way to confirm that a bounds check went away, or that a change such
  as `iter().copied()` over small values had any effect.
- **Branch and cache shape**: hint likely branches via code structure
  (`opt-likely-hint`), or mark the rare branch with `std::hint::cold_path()`
  (*checked*); write iteration that eliminates bounds checks
  (`opt-bounds-check`); organize data for cache-efficient access
  (`opt-cache-friendly`).
- **Remove a bounds check by telling the compiler the length**
  (`S-BOUNDS-SAFE`, extends `opt-bounds-check`) — iterate instead of
  indexing; take a slice before the loop and index the slice; assert the
  range of an index variable. Bounds checks matter less often than expected.
  `get_unchecked` is `unsafe` and a last resort (§6).
- **Iterators**: keep them lazy and collect only when needed
  (`perf-iter-lazy`); don't collect intermediates (`perf-collect-once`) —
  `any`, `find`, `count` and `sum` answer without a collection; avoid `chain`
  in hot loops, where it adds a branch per item (`perf-chain-avoid`).
- **Iterators that do not allocate for the caller** (`S-ITER-ALLOC`, extends
  `perf-collect-once`) — return `impl Iterator<Item = T>` over a `Vec<T>`
  that the caller will only iterate; `extend` a collection directly instead
  of collecting and appending; implement `size_hint` or `ExactSizeIterator`
  on an iterator you write, so `collect` and `extend` can allocate once.
  `filter_map` may beat `filter` then `map`, and `chunks_exact` beats
  `chunks`, with `remainder` for the leftover.
- **Compute a fallback only when it is used** (`S-LAZY-FALLBACK`) —
  `ok_or`, `unwrap_or` and `map_or` evaluate their argument every time. When
  it is expensive, use `ok_or_else`, `unwrap_or_else` and `map_or_else`.
- **Buffer I/O**: `BufReader`/`BufWriter` for many small operations
  (`perf-io-buffering`).
- **Flush a `BufWriter` explicitly** (`S-IO-FLUSH`) — dropping it flushes
  too, and discards any error from doing so. This is a correctness rule
  first: without the call, a failed final write goes unreported.
- **Lock a standard stream once for repeated writes** (`S-IO-LOCK`) —
  `println!` locks stdout on every call. Take `stdout().lock()` and write to
  the guard, and wrap it in a `BufWriter` when there are many writes. The
  same for stdin and stderr.
- **Read lines into one reused buffer** (`S-LINES-REUSE`) — `BufRead::lines`
  allocates a `String` per line. A loop over `read_line` with a single
  `String`, cleared each time, allocates a handful of times in total; it
  needs a body that works on `&str`. `read_until` reads raw bytes and skips
  UTF-8 validation where the input does not need it.

---

## 15. Linting and static verification

- **Use static verification** (`M-STATIC-VERIFICATION`) — `cargo fmt --check`
  (`lint-rustfmt-check`) and clippy in CI.
- **Configure lints at the workspace level** (`lint-workspace-lints`,
  `M-CARGO-WORKSPACE`). A member does not inherit `[workspace.lints]` unless
  it says `[lints] workspace = true`; Cargo's `missing_lints_inheritance`
  lint warns about one that forgot (since Rust 1.100, *checked*).
- **Deny warnings with `build.warnings`, not `RUSTFLAGS=-Dwarnings`**
  (`lint-build-warnings`) — the Cargo setting (stable since Rust 1.97,
  *checked*) fails the build on lint warnings from your own packages only.
  The flag changes the compiler options of every dependency and build
  script, so a new lint in a dependency or a toolchain breaks the build, and
  it invalidates shared caches.
- **Configure Cargo's own lints in `[lints.cargo]`** (`lint-cargo-lints`) —
  since Rust 1.100 `cargo::unused_dependencies` reports a declared dependency
  that nothing uses, which used to need an external tool. *Checked*: set to
  `deny`, `cargo check` fails naming the dependency.
- **Compiler lints** to enable (`M-STATIC-VERIFICATION`):
  `ambiguous_negative_literals`, `missing_debug_implementations`,
  `redundant_imports`, `redundant_lifetimes`, `trivial_numeric_casts`,
  `unused_lifetimes`.
- **Clippy groups** (`M-STATIC-VERIFICATION`, `lint-clippy-groups`): keep the
  five default groups on, `correctness` at deny and `suspicious`, `style`,
  `complexity` and `perf` at warn, written once in `[lints.clippy]` with
  `priority = -1` so a single lint can override its group. Enable
  `pedantic` and `nursery` **selectively**, not wholesale
  (`lint-pedantic-selective`, `lint-clippy-nursery-selected`);
  `clippy::cargo` for published crates (`lint-cargo-metadata`).
- **Clippy restriction lints** worth enabling (`M-STATIC-VERIFICATION`):
  `allow_attributes_without_reason`, `clone_on_ref_ptr`,
  `undocumented_unsafe_blocks`, `unnecessary_safety_comment`; and from
  `nursery`, `too_long_first_doc_paragraph`, which enforces
  `M-FIRST-DOC-SENTENCE`.
- **The panic rules are enforced by lints, not by review**
  (`S-LINT-PANIC-FAMILY`, enforces `err-no-unwrap-prod`,
  `err-expect-bugs-only`, `err-result-over-panic`, `perf-iter-over-index`) —
  warn on `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic` and
  `clippy::indexing_slicing` for the workspace, and permit them where a panic
  is the contract with `#[expect(..., reason = "...")]`: on a test module, or
  on one `expect` whose message says why it cannot fire.
- **Prefer `#[expect]` over `#[allow]`** (`M-LINT-OVERRIDE-EXPECT`,
  `lint-expect-over-allow`) so stale suppressions surface instead of
  lingering. Keep `#[allow]` for generated code and macro output, where a
  lint may fire in some expansions only.
- **Follow Clippy's `perf` lints everywhere, not only in hot code**
  (`S-CLIPPY-PERF`, extends `lint-clippy-groups`) — their suggestions are usually
  the simpler and more idiomatic form as well. Some style lints help speed
  too: `ptr_arg` turns `&Vec<T>` parameters into slices, with less
  indirection.
- **Ban a type you have replaced** (`S-DISALLOWED-TYPES`) — once a project
  standardises on an alternative, such as a faster hash map or another
  `Mutex`, list the standard type under `disallowed-types` in `clippy.toml`.
  Otherwise the original comes back by accident.
- **Warn on missing docs** for public items (`lint-missing-docs`); **require
  documentation on unsafe blocks** (`lint-unsafe-doc`).
- **Enable `unexpected_cfgs`** and declare known cfgs to catch feature-gate
  typos (`lint-cfg-check`).
- **`rustfmt` takes the edition from `Cargo.toml`** (`lint-rustfmt-check`);
  `rustfmt.toml` needs no `edition` key when run through `cargo fmt`.

---

## 16. Testing

- **Unit tests in `#[cfg(test)] mod tests { }`** within each module
  (`test-cfg-test-module`), using `use super::*;` (`test-use-super`).
- **Integration tests under `tests/`** (`test-integration-dir`,
  `M-INTEGRATION-TESTS`).
- **Descriptive test names** explaining what's tested
  (`test-descriptive-names`); **Arrange/Act/Assert** structure
  (`test-arrange-act-assert`).
- **Tests do not assert ground truth** (`M-TAUTOLOGICAL-TESTS`,
  `test-no-tautological`) — a test that restates the implementation or
  asserts a value against itself adds noise, not value. Assert something
  that could be wrong: a hand-computed example, a relation between values,
  an invariant.
- **`#[tokio::test]`** for async tests (`test-tokio-async`);
  **`#[should_panic]`** where panicking is the contract (`test-should-panic`).
- **Traits for dependencies** to enable mocking (`test-mock-traits`),
  with `mockall` when hand-written mocks get unwieldy
  (`test-mockall-mocking`). A trait with a native `async fn` cannot be a
  `dyn` object, so keep the generic parameter for async dependencies. Gate
  `#[automock]` with `cfg_attr(test, ...)` so release builds do not need the
  crate.
- **RAII (`Drop`) fixtures** for automatic cleanup (`test-fixture-raii`);
  `std::mem::DropGuard` for a throwaway guard, `tempfile` for files and
  directories, which also keeps parallel tests apart.
- **Property-based testing with `proptest`** (`test-proptest-properties`);
  **`loom`** to exhaustively test lock-free/concurrent code
  (`test-loom-concurrency`); **snapshot testing with `insta`** for complex or
  serialized output (`test-snapshot-testing`).
- **Doc examples stay executable doctests** (`test-doctest-examples`).
- **Run tests with `cargo-nextest`, and doctests beside it** (`S-NEXTEST`) —
  nextest runs each test in its own process and does not run doctests, so the
  test gate is `cargo nextest run` followed by `cargo test --doc`. Declare
  `nextest-version = { required = "..." }` in `.config/nextest.toml`, so an
  older runner stops with an error and does not silently ignore configuration
  keys it does not know.
- **No retries** (`S-NO-RETRIES`) — `retries = 0` in every profile. A retry
  hides a flaky test, and a flaky suite makes mutation testing draw wrong
  conclusions. Fix or delete a flaky test.
- **Quiet on success, complete on failure** (`S-QUIET-SUCCESS`) —
  `success-output = "never"`, failure output shown in full, and
  `fail-fast = false` where one run should report every failure. A slow test
  is killed after a stated time and counts as failed; say so in the comment
  beside `slow-timeout`.
- **A passing test run has executed tests** (`S-TESTS-EXECUTED`) — a filter
  that matches nothing, or a crate whose tests are all behind a disabled
  `cfg`, exits 0. A gate reads the executed-test count from the runner's
  report (nextest's JUnit output) and fails on zero.
- **Mutation testing measures whether the tests would notice a change**
  (`S-MUTATION`) — run `cargo-mutants` on changed code for components that
  matter. Every missed mutant is either a missing assertion or code that does
  nothing, and both are worth knowing: on first use here it found an untested
  function, two redundant conditions and an unused trait impl. It needs
  hermetic, deterministic tests. Exclude proof harnesses, which `cargo test`
  never compiles, in `.cargo/mutants.toml`. A mutant that makes a test hang
  is reported as a timeout and counts as caught.
- **Prove small invariants with Kani** (`S-PROOF-HARNESS`) — a
  `#[kani::proof]` harness in a `#[cfg(kani)] mod proofs` checks a property
  for every input, where a property test samples. It fits pure logic over
  small domains: orderings, state transitions, arithmetic bounds. Loops need
  an unwind bound; function contracts let a verified function stand in for
  its body in callers' proofs. Declare the cfg under `unexpected_cfgs`
  (`lint-cfg-check`).
- **A proved function still has a test** (`S-PROOF-NEEDS-TEST`) — proofs and
  tests run under different commands. Code covered only by a proof is
  unprotected whenever the proofs are not run, and mutation testing reports
  it as untested. Run both in the same gate.
- **Check that a proof can fail** (`S-PROOF-NOT-VACUOUS`) — when adding a
  harness, break the code once and confirm the proof fails. An assumption
  that excludes every input makes any assertion pass.
- **Test utilities are feature gated** (`M-TEST-UTIL`,
  `test-utils-feature-gated`) so production builds can't bypass safety
  checks: one additive feature named `test-util`, which downstream crates
  enable from their `dev-dependencies`.
- **Regression discipline**: every bug fix gets a test that fails on the old
  code. Never weaken an assertion to make a fix pass — a changed assertion
  should be *stronger* or reflect a deliberately changed contract.

---

## 17. Documentation

- **Crate-level docs are thorough and include examples** (`C-CRATE-DOC`, RFC
  1687); **comprehensive module documentation** with `//!`
  (`M-MODULE-DOCS`, `doc-module-inner`).
- **Document all public items** with `///` (`doc-all-public`,
  `lint-missing-docs`).
- **Canonical sections** (`M-CANONICAL-DOCS`, `C-FAILURE`): `# Errors` for
  fallible functions (`doc-errors-section`), `# Panics` for functions that can
  panic (`doc-panics-section`), `# Safety` for `unsafe fn`
  (`doc-safety-section`), `# Examples` for runnable code
  (`doc-examples-section`). Errors/panics documentation applies to trait methods
  whose impls are allowed to fail or panic. Since Rust 1.99 `#[doc(cfg(...))]`
  only adds the availability badge and no longer decides whether a doctest
  runs; gate the example with a real `#[cfg]`.
- **First sentence is one line, ~15 words**, independently skimmable
  (`M-FIRST-DOC-SENTENCE`, `doc-first-sentence`).
- **`#[doc(alias = "...")]` for the name a user will search for**
  (`doc-alias-suggestions`) — rustdoc search finds the item under it, and
  since Rust 1.99 the compiler suggests the item when a call to the alias
  fails. Add the names people really bring from similar APIs.
- **All items have a rustdoc example** (`C-EXAMPLE`) — applied within reason; a
  link to a related item's example can suffice. **An example shows *why* you'd
  use the item, not mechanically *how* to call it** — `hello.clone();` is a bad
  `Clone` example.
- **Examples use `?`, never `try!`/`unwrap`** (`C-QUESTION-MARK`,
  `doc-question-mark`) — example code gets copied verbatim; unwrapping should be
  the reader's conscious choice. Hide the scaffolding with `#`
  (`doc-hidden-setup`):
  ```text
  /// ```rust
  /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
  /// your; example?; code;
  /// #     Ok(())
  /// # }
  /// ```
  ```
- **Prose contains hyperlinks** (`C-LINK`, RFC 1574 "link all the things") —
  use intra-doc links to connect types and functions (`doc-intra-links`).
- **Mark `pub use` items `#[doc(inline)]`** so re-exports read as siblings
  (`M-DOC-INLINE`).
- **Rustdoc hides unhelpful implementation details** (`C-HIDDEN`) — e.g. a
  `From<PrivateError> for PublicError` impl a user can never invoke gets
  `#[doc(hidden)]`; `pub(crate)` keeps internals off the public surface
  entirely.
- **Unify README and crate docs** with
  `#![doc = include_str!("../README.md")]` (`doc-crate-readme`).
- **Document magic values** — why the value was chosen, side effects, and
  external-system interactions (`M-DOCUMENTED-MAGIC`); prefer **named
  constants** over inline magic values.
- **`Cargo.toml` metadata** for published crates (`C-METADATA`,
  `doc-cargo-metadata`): `authors`, `description`, `license`, `repository`,
  `keywords`, `categories`; optionally `documentation` and `homepage` (only
  when they'd point somewhere other than docs.rs / the repository).
- **Release notes document all significant changes** (`C-RELNOTES`) with
  breaking changes (per RFC 1105) clearly identified; every published release
  gets a corresponding annotated VCS tag.
- **Avoid meta design documentation** (`M-NO-META-DESIGN-DOCUMENTATION`) — keep
  docs focused on what's relevant to users, not commentary about the
  documentation process.

---

## 18. Project structure

- **Common settings come from the workspace `Cargo.toml`**
  (`M-CARGO-WORKSPACE`); **the workspace lists and versions all crates**
  (`M-CRATES-IN-WORKSPACE`); **use workspace dependency inheritance**
  (`proj-workspace-deps`) — `dep = { workspace = true }`. `optional` is set
  in the member, not in `[workspace.dependencies]`; `[workspace.package]`
  shares version, edition and licence the same way.
- **All crates are siblings in one folder** (`M-CRATES-FLAT-FOLDER`);
  **workspaces for large projects** (`proj-workspace-large`), **flat layout for
  small ones** (`proj-flat-small`).
- **If in doubt, split the crate** (`M-SMALLER-CRATES`) — faster compiles,
  better modularity; **modules are balanced in size and scope**
  (`M-BALANCED-MODULES`).
- **Organize modules by feature, not type** (`proj-mod-by-feature`); **`mod.rs`
  for multi-file modules** (`proj-mod-rs-dir`).
- **Keep `main.rs` minimal, logic in `lib.rs`** (`proj-lib-main-split`) —
  nothing can use a binary crate's `pub` items, and the allow-by-default
  `dead_code_pub_in_binary` lint (since Rust 1.97) reports the unused ones;
  **multiple binaries in `src/bin/`** (`proj-bin-dir`).
- **Visibility**: `pub(crate)` for internal APIs (`proj-pub-crate-internal`),
  `pub(super)` for parent-only (`proj-pub-super-parent`), targeted `pub use`
  for the public surface (`proj-pub-use-reexport`).
- **New crates target the latest edition** (`M-LATEST-EDITION`); **MSRV is
  declared and conservatively updated** (`M-MSRV`, `proj-msrv-declare` —
  `rust-version` in `Cargo.toml`, tested in CI). With `resolver = "3"`,
  `cargo add` and `cargo update` pick the newest dependency versions that
  fit it.
- **Pin the build toolchain in the repository** (`S-TOOLCHAIN-PIN`) — a
  `rust-toolchain.toml` naming the exact release and the components the
  checks use (`clippy`, `rustfmt`), so every developer and CI build with the
  same compiler. This is separate from the MSRV, which is the oldest compiler
  the crate promises to support.
- **Keep `rust-version` at a level your verifiers accept**
  (`S-MSRV-VERIFIERS`, refines `M-MSRV`) — tools that bundle their own
  compiler, Kani among them, refuse a package whose `rust-version` is newer
  than theirs. A patch-level `rust-version` such as `1.100.1` locked Kani's
  `1.100.0` toolchain out; the minor version `1.100` did not.
- **Resolve only crate versions that have aged** (`S-PUBLISH-AGE`,
  `proj-dependency-cooldown`) — in
  `.cargo/config.toml`:
  ```toml
  [registry]
  global-min-publish-age = "3 days"
  ```
  Cargo then refuses to select a version published more recently, which
  keeps a freshly published malicious or broken release out. It applies when
  dependencies are resolved, not to an existing lock file, so resolve again
  after adding it. On first use here it rejected a 36-hour-old release that
  `cargo add` had just selected.
- **Commit `Cargo.lock`** for every workspace that builds a binary or runs
  CI (`S-LOCKFILE`), so builds are reproducible and a dependency change is a
  reviewed diff.
- **Pin the external tools the checks depend on** (`S-TOOL-PINS`) — a check
  is only as reproducible as the tools it runs. Record the expected version
  of each (`cargo-nextest`, secret scanner, verifier), check it before use,
  and use a tool's own minimum-version setting where it has one
  (`nextest-version`). Changing a pin is a reviewed change.
- **Features are strictly additive** (`M-FEATURES-ADDITIVE`,
  `proj-feature-additive`).
- **Keep `build.rs` minimal, deterministic, idempotent**
  (`proj-build-rs-minimal`).
- **Public dependencies of a stable crate are stable** (`C-STABLE`) — a crate
  can't be ≥1.0 unless every crate whose types appear in its public API is too.
  The subtle trap: an `impl From<other_crate::Error> for MyError` puts
  `other_crate` in your public API *even when* the variant holding it is
  private, because the impl itself is public.
- **Crate and dependencies have a permissive license** (`C-PERMISSIVE`) —
  dual `MIT OR Apache-2.0` is the Rust-ecosystem default for maximum
  compatibility; a permissively-licensed crate should generally only depend on
  permissively-licensed crates.
- **Find what makes the build slow before restructuring it**
  (`S-COMPILE-TIMINGS`) — `cargo build --timings` charts every crate's build
  and shows a large crate that holds up the rest; `cargo llvm-lines` ranks
  functions by the LLVM IR they generate, where generic functions lead;
  `-Zmacro-stats` on nightly measures the code each macro emits, and
  `cargo-expand` shows it.
- **Keep the body of a generic function out of the generic part**
  (`S-GENERIC-INNER`) — a generic function is compiled once per set of type
  arguments. Convert the argument, then call a non-generic inner function
  that holds the body, as `std::fs::read` does with `AsRef<Path>`. It reduces
  compile time and binary size.

---

## 19. Designing for AI agents

- **Design with AI use in mind** (`M-DESIGN-FOR-AI`) — maximize the utility
  agents get from the codebase.
- **Rust code solves Rust problems** (`M-RUST-SHAPED`) — write idiomatic Rust,
  not a transliteration of another language's shape.
- **Items are only visible through one path** (`M-SINGLE-ITEM-PATH`) — one
  clutter-free path per type, no convenience aliases.
- **Avoid meta design documentation** (`M-NO-META-DESIGN-DOCUMENTATION`).
- **Tests do not assert ground truth** (`M-TAUTOLOGICAL-TESTS`).

---

## 20. Anti-pattern checklist

A fast pre-commit scan; each is the negative form of a rule above.

| Anti-pattern | Rule | See |
|---|---|---|
| Cloning where borrowing works | `own-borrow-over-clone` | §2 |
| `&String` or `&Vec<T>` where `&str` or `&[T]` works | `own-slice-over-vec` | §2 |
| Indexing where iterators work | `perf-iter-over-index` | §2 |
| Strings where enums/newtypes belong | `type-no-stringly` | §3.3 |
| `Box<dyn Trait>` where `impl Trait` works | `trait-dyn-vs-generic` | §3.6 |
| Over-abstraction with excessive generics | `anti-over-abstraction` | §3.6 |
| Silently ignoring errors | `anti-empty-catch` | §5.2 |
| `.unwrap()` in production code | `err-no-unwrap-prod` | §5.2 |
| `expect()` for recoverable errors | `err-expect-bugs-only` | §5.2 |
| Panicking on expected/recoverable errors | `err-result-over-panic` | §5.2 |
| `format!` in hot paths | `mem-write-over-format` | §8.1 |
| Locks held across `.await` | `async-no-lock-await` | §9.2 |
| Copying data out of an `Arc` before `.await` | `async-clone-before-await` | §9.2 |
| Optimizing before profiling | `perf-profile-first` | §14 |
| Collecting intermediate iterators | `perf-collect-once` | §14 |
| `RUSTFLAGS=-Dwarnings` in CI | `lint-build-warnings` | §15 |
| A test that restates the code under test | `test-no-tautological` | §16 |

Upstream rust-skills folded most of its `anti-*` rules into the rule that
states the behaviour wanted; the table cites those.

---

## Appendix: rule coverage

Every upstream rule is represented above — verified mechanically by diffing
every rule ID in each upstream repo against the IDs cited in this file, in
both directions, so a rule removed upstream is not still cited here:
**55/55** `C-*`, **90/90** `M-*`, **268/268** rust-skills. (The one apparent
exception, `C-HTML-ROOT`, is a dangling link in upstream's own
`checklist.md` — no such section exists in the api-guidelines source, so
there is no rule to carry over.)

Counts by source:

- **api-guidelines** — 55 `C-*` rules: Naming 7 (§1), Interoperability 8
  (§3.1–3.2, §11), Macros 5 (§12), Documentation 8 (§17), Predictability 7
  (§1.2, §3.1, §3.4–3.5), Flexibility 4 (§2, §3.6, §4), Type safety 4 (§3.3–3.4),
  Dependability 3 (§5.4, §15/§3.3), Debuggability 2 (§3.1), Future-proofing 4
  (§3.7), Necessities 2 (§18).
- **microsoft/rust-guidelines** — 90 `M-*` rules: Universal 11, Apps 3, AI 5
  (§19), Correctness 7 (§5.3, §6), Docs 4 (§17), FFI 3 (§7), Libs/Building 3,
  Libs/Interop 7, Libs/Resilience 9, Libs/UX 14, Macros 8 (§12), Performance 11
  (§8–9, §13–14), Project 5 (§18). (The Safety category upstream contains only a
  README, no rules.)
- **rust-skills** — 268 rules across 26 prefixes: `own` 12 (§2), `err` 11 (§5),
  `mem` 20 (§8.1), `unsafe` 8 (§6), `api` 23 (§3), `async` 20 (§9.2), `conc` 4
  (§9.1), `opt` 11 (§14), `num` 5 (§10.1), `type` 13 (§3.3), `trait` 6 (§4),
  `conv` 3 (§3.2), `const` 4 (§10.2), `serde` 8 (§11), `pat` 5 (§10.4), `macro`
  10 (§12), `closure` 5 (§10.3), `coll` 4 (§8.2), `name` 16 (§1), `test` 17
  (§16), `doc` 13 (§17), `obs` 8 (§13), `perf` 13 (§14), `proj` 15 (§18), `lint`
  12 (§15), `anti` 2 (§20).

Since the previous comparison rust-skills added 25 rules, 18 of them its own
restatements of Microsoft guidelines this file already carried, and removed
22: 17 folded into the rule stating the wanted behaviour, 5 clippy-group
rules folded into `lint-clippy-groups`. microsoft/rust-guidelines added
`M-MACRO-VERSION-PIN`.

**Local additions** — 57 `S-*` rules, listed with their sources under
"Local additions" at the top: errors 2 (§5.1), FFI 1 (§7), memory and
collections 7 (§8), concurrency 5 (§9), observability 1 (§13), performance
23 (§14), linting 3 (§15), testing 8 (§16), project 7 (§18). They are not
part of any upstream collection.

When a situation isn't covered here, consult the upstream source directly
(sources table at the top) rather than guessing — all three evolve.
