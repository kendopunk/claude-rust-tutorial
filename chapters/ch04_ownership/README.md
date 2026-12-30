# Chapter 4: Ownership

Moves, copies, partial moves, taking values out of containers, and avoiding unnecessary clones.

| # | Exercise | Type |
|---|---|---|
| 1 | [Used after it was given away](src/bin/e04_01_use_after_move.rs) | Fix |
| 2 | [Which types are Copy?](src/bin/e04_02_copy_or_move.rs) | Predict |
| 3 | [A loop that eats its vector](src/bin/e04_03_moved_in_loop.rs) | Fix |
| 4 | [Moving out of part of a struct](src/bin/e04_04_partial_move.rs) | Fix |
| 5 | [Ownership in, ownership out](src/bin/e04_05_reuse_allocation.rs) | Implement |
| 6 | [Taking an element out of a Vec](src/bin/e04_06_out_of_vec.rs) | Fix |
| 7 | [Taking a value from behind &mut](src/bin/e04_07_option_take.rs) | Implement |
| 8 | [Releasing something early](src/bin/e04_08_early_drop.rs) | Debug |
| 9 | [Returning a closure that owns its data](src/bin/e04_09_closure_move.rs) | Fix |
| 10 | [Changing an enum through &mut](src/bin/e04_10_state_machine.rs) | Implement |
| 11 | [Consuming a recursive structure](src/bin/e04_11_consume_tree.rs) | Implement |
| 12 | [Sorting into two piles](src/bin/e04_12_partition_owned.rs) | Implement |
| 13 | [Spend at most one clone](src/bin/e04_13_fewer_clones.rs) | Debug |
| 14 | [Matching without consuming](src/bin/e04_14_match_moves.rs) | Fix |
| 15 | [Returning a reference to a local](src/bin/e04_15_dangling_return.rs) | Fix |

Check one with `cargo ex 4 <#>`, or the whole chapter with `cargo ex progress 4`.
Answers: [appendix/ch04_ownership](../../appendix/ch04_ownership/src/bin/)
