# Chapter 5: References and Borrowing

Aliasing rules, reborrowing, split borrows, returning references, and first contact with lifetimes.

| # | Exercise | Type |
|---|---|---|
| 1 | [Shared XOR mutable](src/bin/e05_01_push_while_borrowed.rs) | Fix |
| 2 | [Borrowing two fields at once](src/bin/e05_02_split_fields.rs) | Fix |
| 3 | [Borrowed value does not live long enough](src/bin/e05_03_outlives.rs) | Fix |
| 4 | [Two mutable borrows of one slice](src/bin/e05_04_disjoint_halves.rs) | Implement |
| 5 | [Annotating lifetimes](src/bin/e05_05_longest.rs) | Fix |
| 6 | [Comparing references](src/bin/e05_06_compare_refs.rs) | Predict |
| 7 | [`&mut` moves too](src/bin/e05_07_reborrow.rs) | Fix |
| 8 | [Returning a mutable reference](src/bin/e05_08_largest_mut.rs) | Implement |
| 9 | [A struct that borrows](src/bin/e05_09_struct_with_ref.rs) | Fix |
| 10 | [Walking a list with &mut](src/bin/e05_10_cursor_list.rs) | Implement |
| 11 | [Accept the most general borrow](src/bin/e05_11_flexible_params.rs) | Fix |
| 12 | [Changing what you're looping over](src/bin/e05_12_mutate_while_iterating.rs) | Fix |
| 13 | [The conditional return problem](src/bin/e05_13_get_or_insert.rs) | Fix |
| 14 | [A reference to a reference](src/bin/e05_14_advance_cursor.rs) | Implement |
| 15 | [Two elements, both mutable](src/bin/e05_15_transfer.rs) | Implement |

Check one with `cargo ex 5 <#>`, or the whole chapter with `cargo ex progress 5`.
Answers: [appendix/ch05_borrowing](../../appendix/ch05_borrowing/src/bin/)
