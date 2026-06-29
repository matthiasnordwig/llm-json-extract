# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-06-29
### Added
- Initial release ported from Matrix enterprise graph extraction pipeline.
- `extract()` and `extract_typed()` for standard JSON extraction.
- `extract_items()` for flexible Object/Array/Indexed Map array deserialization.
- `strip_reasoning()` support for `<think>`, `<thought>`, `<thinking>`, and `<reasoning>` blocks.
- `extract_key_value_objects()` regex fallback for fully truncated or destroyed JSON chunks.
