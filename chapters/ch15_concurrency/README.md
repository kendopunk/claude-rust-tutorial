# Chapter 15: Concurrency and Threads

Threads and scopes, channels, locks, atomics, Send and Sync, and patterns that avoid deadlock.

| # | Exercise | Type |
|---|---|---|
| 1 | [Spawning and collecting results](src/bin/e15_01_spawn_join.rs) | Implement |
| 2 | [Threads need to own their data](src/bin/e15_02_move_into_thread.rs) | Fix |
| 3 | [Borrowing with scoped threads](src/bin/e15_03_scoped_threads.rs) | Implement |
| 4 | [Message passing](src/bin/e15_04_channel.rs) | Implement |
| 5 | [Shared mutable state](src/bin/e15_05_arc_mutex.rs) | Implement |
| 6 | [`Rc` cannot be sent between threads safely](src/bin/e15_06_not_send.rs) | Fix |
| 7 | [Send and Sync](src/bin/e15_07_send_sync.rs) | Predict |
| 8 | [Many readers, few writers](src/bin/e15_08_rwlock.rs) | Implement |
| 9 | [Compare-and-swap](src/bin/e15_09_atomic_max.rs) | Implement |
| 10 | [Waiting for a condition](src/bin/e15_10_condvar.rs) | Implement |
| 11 | [Avoiding deadlock](src/bin/e15_11_lock_order.rs) | Implement |
| 12 | [When a thread panics](src/bin/e15_12_thread_panics.rs) | Implement |
| 13 | [A small thread pool](src/bin/e15_13_worker_pool.rs) | Implement |
| 14 | [A pipeline with back pressure](src/bin/e15_14_pipeline.rs) | Implement |
| 15 | [A parallel map that keeps order](src/bin/e15_15_parallel_map.rs) | Implement |

Check one with `cargo ex 15 <#>`, or the whole chapter with `cargo ex progress 15`.
Answers: [appendix/ch15_concurrency](../../appendix/ch15_concurrency/src/bin/)
