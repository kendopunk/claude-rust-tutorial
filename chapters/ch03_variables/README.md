# Chapter 3: Variables and Mutability

Bindings, shadowing, constants and statics, mutable references, and controlled interior mutability.

| # | Exercise | Type |
|---|---|---|
| 1 | [Mutability at both ends](src/bin/e03_01_out_params.rs) | Fix |
| 2 | [Shadowing or mutating?](src/bin/e03_02_shadow_in_loop.rs) | Predict |
| 3 | [Declared now, initialized later](src/bin/e03_03_deferred_init.rs) | Fix |
| 4 | [`let mut r = &x` versus `let r = &mut x`](src/bin/e03_04_binding_vs_ref.rs) | Fix |
| 5 | [A global counter](src/bin/e03_05_atomic_static.rs) | Implement |
| 6 | [Globals that need run-time setup](src/bin/e03_06_lazy_static_table.rs) | Fix |
| 7 | [Mutability inside patterns](src/bin/e03_07_mixed_pattern.rs) | Fix |
| 8 | [Mutation behind a shared reference](src/bin/e03_08_cell_counter.rs) | Implement |
| 9 | [swap, replace and take](src/bin/e03_09_mem_tools.rs) | Implement |
| 10 | [Assignment copies, or does it?](src/bin/e03_10_copy_then_mutate.rs) | Predict |
| 11 | [Same name, new type](src/bin/e03_11_shadow_type.rs) | Fix |
| 12 | [Changing elements in place](src/bin/e03_12_iterate_mutably.rs) | Fix |
| 13 | [mut self](src/bin/e03_13_consuming_builder.rs) | Implement |
| 14 | [Mutating inside an Option](src/bin/e03_14_mutate_in_option.rs) | Debug |
| 15 | [A const is not a place](src/bin/e03_15_const_vs_static.rs) | Predict |

Check one with `cargo ex 3 <#>`, or the whole chapter with `cargo ex progress 3`.
Answers: [appendix/ch03_variables](../../appendix/ch03_variables/src/bin/)
