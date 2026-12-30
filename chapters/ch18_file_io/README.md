# Chapter 18: File I/O

Reading and writing text and binary files, buffering, seeking, paths and directories, atomic updates and testable I/O.

| # | Exercise | Type |
|---|---|---|
| 1 | [Reading a whole file](src/bin/e18_01_read_whole.rs) | Implement |
| 2 | [Line by line](src/bin/e18_02_buffered_lines.rs) | Implement |
| 3 | [Opening with options](src/bin/e18_03_append_log.rs) | Debug |
| 4 | [I/O you can test without files](src/bin/e18_04_generic_io.rs) | Implement |
| 5 | [Reacting to particular errors](src/bin/e18_05_error_kinds.rs) | Implement |
| 6 | [Working with paths](src/bin/e18_06_paths.rs) | Implement |
| 7 | [Walking a directory tree](src/bin/e18_07_walk.rs) | Implement |
| 8 | [Seeking](src/bin/e18_08_seek_tail.rs) | Implement |
| 9 | [Binary formats](src/bin/e18_09_binary_records.rs) | Implement |
| 10 | [Filtering a large file](src/bin/e18_10_streaming_filter.rs) | Implement |
| 11 | [Errors that vanish on drop](src/bin/e18_11_lost_errors.rs) | Debug |
| 12 | [Replacing a file safely](src/bin/e18_12_atomic_write.rs) | Implement |
| 13 | [JSON with serde](src/bin/e18_13_json_config.rs) | Implement |
| 14 | [Creating exclusively](src/bin/e18_14_lock_file.rs) | Implement |
| 15 | [Your own Write adaptor](src/bin/e18_15_write_adaptor.rs) | Implement |

Check one with `cargo ex 18 <#>`, or the whole chapter with `cargo ex progress 18`.
Answers: [appendix/ch18_file_io](../../appendix/ch18_file_io/src/bin/)
