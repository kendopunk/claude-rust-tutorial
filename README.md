# Rust Refresher

271 exercises in 18 chapters, for someone who used to be fluent in Rust and wants to get back there.
Each exercise is one self-contained file with its own hints and tests. Answers, with a short
explanation of _why_, are in [appendix/](appendix/).

## Working on an exercise

```sh
cargo ex list            # all chapters
cargo ex list 4          # the exercises in chapter 4
cargo ex 4 3             # check exercise 4.3 (compiles it and runs its tests)
cargo ex run 4 3         # run its main(), your scratch space
cargo ex answer 4 3      # print where the answer is
cargo ex progress 4      # which exercises in chapter 4 are done
cargo ex progress        # the same for everything (slow the first time)
```

`cargo ex` is an alias for the small program in [runner/](runner/src/main.rs). Without it:

```sh
cargo test -p ch04_ownership --bin e04_03_moved_in_loop
```

There are four types of exercise:

| Type      | What to do                                                    |
| --------- | ------------------------------------------------------------- |
| Fix       | The file doesn't compile. Make it compile and pass its tests. |
| Implement | Replace each `todo!()`.                                       |
| Predict   | Fill in the answers _before_ you run anything.                |
| Debug     | It compiles, but it's wrong. Find out why.                    |

Don't change the tests. **Unsolved exercises are supposed to fail**, so expect red squiggles in your
editor, and don't use `cargo test --workspace`. A plain `cargo build` only builds the runner.

Run `git init` and commit before you start; then `git checkout <file>` resets an exercise.

## Chapters

|     | Chapter                                                       |     | Chapter                                                         |
| --- | ------------------------------------------------------------- | --- | --------------------------------------------------------------- |
| 1   | [Basic Rust](chapters/ch01_basics/README.md)                  | 10  | [Error handling](chapters/ch10_errors/README.md)                |
| 2   | [Data types](chapters/ch02_data_types/README.md)              | 11  | [Generics, traits, lifetimes](chapters/ch11_generics/README.md) |
| 3   | [Variables and mutability](chapters/ch03_variables/README.md) | 12  | [Closures](chapters/ch12_closures/README.md)                    |
| 4   | [Ownership](chapters/ch04_ownership/README.md)                | 13  | [Iterators](chapters/ch13_iterators/README.md)                  |
| 5   | [References and borrowing](chapters/ch05_borrowing/README.md) | 14  | [Smart pointers](chapters/ch14_smart_pointers/README.md)        |
| 6   | [Slices](chapters/ch06_slices/README.md)                      | 15  | [Concurrency and threads](chapters/ch15_concurrency/README.md)  |
| 7   | [Structs](chapters/ch07_structs/README.md)                    | 16  | [Async](chapters/ch16_async/README.md)                          |
| 8   | [Patterns, match, enum](chapters/ch08_patterns/README.md)     | 17  | [Web scraping](chapters/ch17_scraping/README.md)                |
| 9   | [Collections](chapters/ch09_collections/README.md)            | 18  | [File I/O](chapters/ch18_file_io/README.md)                     |

All tests run offline; chapter 17 uses embedded HTML and a small local server. Cargo needs the
internet once, to download the dependencies of chapters 16 to 18.

## Layout

```text
chapters/chNN_topic/src/bin/eNN_MM_name.rs   the exercises
appendix/chNN_topic/src/bin/sNN_MM_name.rs   the answers, with the same tests
runner/                                      the `cargo ex` command
```

Why a workspace with one _binary_ per exercise? Each `src/bin` file is compiled separately, so an
exercise that doesn't compile can't get in the way of the others, and heavy dependencies such as
Tokio are limited to the chapters that need them.

## Ideas for more chapters

In the order I'd add them:

1. **Testing**: unit, integration and doc tests, property tests, benchmarks
2. **Modules, crates and Cargo**: visibility, features, workspaces, API design
3. **Serde in depth**: enum representations, custom (de)serialization
4. **Macros**: `macro_rules!`, then a first derive macro
5. **Unsafe and FFI**: raw pointers, soundness, Miri, calling C
6. **Performance**: profiling, allocation, data layout, `rayon`
7. **Building a CLI**: `clap`, `anyhow`/`thiserror`, `tracing`, as a capstone project
