# Chapter 10: Error Handling

Result and Option plumbing, custom error types, conversions, context, sources, and when to panic.

| # | Exercise | Type |
|---|---|---|
| 1 | [`?` needs somewhere to go](src/bin/e10_01_question_mark.rs) | Fix |
| 2 | [Collecting into a Result](src/bin/e10_02_collect_results.rs) | Implement |
| 3 | [A proper error type](src/bin/e10_03_custom_error.rs) | Implement |
| 4 | [Letting ? convert errors](src/bin/e10_04_from_conversion.rs) | Fix |
| 5 | [From Option to Result and back](src/bin/e10_05_option_to_result.rs) | Implement |
| 6 | [Any error will do](src/bin/e10_06_boxed_errors.rs) | Implement |
| 7 | [Adding context to errors](src/bin/e10_07_context.rs) | Implement |
| 8 | [Walking the chain of causes](src/bin/e10_08_source_chain.rs) | Implement |
| 9 | [Eager and lazy fallbacks](src/bin/e10_09_eager_or_lazy.rs) | Predict |
| 10 | [Keeping the good and the bad](src/bin/e10_10_partition_results.rs) | Implement |
| 11 | [Reporting every problem at once](src/bin/e10_11_validate_all.rs) | Implement |
| 12 | [Recovering the concrete error](src/bin/e10_12_downcast.rs) | Implement |
| 13 | [Retrying a fallible operation](src/bin/e10_13_retry.rs) | Implement |
| 14 | [Bugs panic, bad input doesn't](src/bin/e10_14_panic_or_result.rs) | Implement |
| 15 | [Putting it together](src/bin/e10_15_config_parser.rs) | Implement |

Check one with `cargo ex 10 <#>`, or the whole chapter with `cargo ex progress 10`.
Answers: [appendix/ch10_errors](../../appendix/ch10_errors/src/bin/)
