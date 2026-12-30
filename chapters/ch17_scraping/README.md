# Chapter 17: Web Scraping and Data Extraction

CSS selectors, tables, missing data, links, regular expressions, embedded JSON, HTTP and polite crawling. Everything runs offline, against HTML in the exercise or a tiny local server.

| # | Exercise | Type |
|---|---|---|
| 1 | [Finding an element](src/bin/e17_01_select_text.rs) | Implement |
| 2 | [Precise selectors](src/bin/e17_02_select_list.rs) | Implement |
| 3 | [Links and attributes](src/bin/e17_03_attributes.rs) | Implement |
| 4 | [Tables to structs](src/bin/e17_04_table.rs) | Implement |
| 5 | [Cleaning up numbers](src/bin/e17_05_prices.rs) | Implement |
| 6 | [Coping with incomplete data](src/bin/e17_06_missing_fields.rs) | Implement |
| 7 | [Resolving relative links](src/bin/e17_07_resolve_urls.rs) | Implement |
| 8 | [Regular expressions on text](src/bin/e17_08_regex_extract.rs) | Implement |
| 9 | [Structured data hiding in the page](src/bin/e17_09_json_ld.rs) | Implement |
| 10 | [Following "next" links](src/bin/e17_10_pagination.rs) | Implement |
| 11 | [Making real requests](src/bin/e17_11_http_get.rs) | Implement |
| 12 | [Respecting robots.txt](src/bin/e17_12_robots.rs) | Implement |
| 13 | [Rate limiting](src/bin/e17_13_polite_fetching.rs) | Implement |
| 14 | [A breadth-first crawler](src/bin/e17_14_crawler.rs) | Implement |
| 15 | [Exporting what you found](src/bin/e17_15_export_csv.rs) | Implement |

Check one with `cargo ex 17 <#>`, or the whole chapter with `cargo ex progress 17`.
Answers: [appendix/ch17_scraping](../../appendix/ch17_scraping/src/bin/)
