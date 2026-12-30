# Chapter 14: Smart Pointers

Box, Deref and Drop, shared ownership with Rc and Weak, interior mutability with RefCell, and Cow.

| # | Exercise | Type |
|---|---|---|
| 1 | [Types of infinite size](src/bin/e14_01_recursive_box.rs) | Fix |
| 2 | [Implementing Deref](src/bin/e14_02_deref.rs) | Fix |
| 3 | [Counting owners](src/bin/e14_03_rc_counts.rs) | Predict |
| 4 | [RefCell for a test double](src/bin/e14_04_refcell_mock.rs) | Implement |
| 5 | [Rc<RefCell<T>>](src/bin/e14_05_shared_account.rs) | Implement |
| 6 | [Trees with parent links](src/bin/e14_06_weak_parent.rs) | Implement |
| 7 | [already borrowed: BorrowMutError](src/bin/e14_07_double_borrow.rs) | Debug |
| 8 | [Checking at run time](src/bin/e14_08_try_borrow.rs) | Predict |
| 9 | [A stack made of boxes](src/bin/e14_09_linked_stack.rs) | Implement |
| 10 | [Copy-on-write with Rc](src/bin/e14_10_make_mut.rs) | Implement |
| 11 | [Getting the value back out](src/bin/e14_11_unwrap_rc.rs) | Implement |
| 12 | [Allocating only when necessary](src/bin/e14_12_cow.rs) | Implement |
| 13 | [A leak in safe Rust](src/bin/e14_13_cycle_leak.rs) | Debug |
| 14 | [Caching behind &self](src/bin/e14_14_once_cell.rs) | Implement |
| 15 | [Observers that may disappear](src/bin/e14_15_observers.rs) | Implement |

Check one with `cargo ex 14 <#>`, or the whole chapter with `cargo ex progress 14`.
Answers: [appendix/ch14_smart_pointers](../../appendix/ch14_smart_pointers/src/bin/)
