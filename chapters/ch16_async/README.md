# Chapter 16: Fundamentals of Asynchronous Programming

Futures, async/await, tasks, joining and racing, streams, and what happens underneath, using Tokio and futures.

| # | Exercise | Type |
|---|---|---|
| 1 | [Calling isn't running](src/bin/e16_01_missing_await.rs) | Fix |
| 2 | [When does async code run?](src/bin/e16_02_lazy_futures.rs) | Predict |
| 3 | [Sequential or concurrent?](src/bin/e16_03_join_concurrently.rs) | Debug |
| 4 | [Spawning tasks](src/bin/e16_04_spawn_tasks.rs) | Implement |
| 5 | [Implementing Future](src/bin/e16_05_handwritten_future.rs) | Implement |
| 6 | [Limiting how long you wait](src/bin/e16_06_timeout.rs) | Implement |
| 7 | [Racing futures](src/bin/e16_07_select.rs) | Implement |
| 8 | [The actor pattern](src/bin/e16_08_actor.rs) | Implement |
| 9 | [A lock held across an await](src/bin/e16_09_guard_across_await.rs) | Fix |
| 10 | [Consuming a stream](src/bin/e16_10_streams.rs) | Implement |
| 11 | [Limited concurrency with streams](src/bin/e16_11_buffered.rs) | Implement |
| 12 | [Implementing Stream](src/bin/e16_12_implement_stream.rs) | Implement |
| 13 | [Failing fast](src/bin/e16_13_try_join.rs) | Implement |
| 14 | [Don't block the runtime](src/bin/e16_14_blocking.rs) | Debug |
| 15 | [Your own tiny executor](src/bin/e16_15_block_on.rs) | Implement |

Check one with `cargo ex 16 <#>`, or the whole chapter with `cargo ex progress 16`.
Answers: [appendix/ch16_async](../../appendix/ch16_async/src/bin/)
