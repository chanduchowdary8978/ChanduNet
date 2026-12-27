# ChanduNet — Changelog

## Current source baseline

The nested ChanduNet source contains a remediation revision with static safety corrections, transactional browser-batch persistence, deduplication migration, bounded counters, browser-specific Native Messaging registration, export-path constraints and fail-closed ETW/DNS parsing.

## Important release note

This source revision is explicitly not a built, runtime-tested, signed or benchmarked Windows release. Per-process ETW attribution and DNS query history remain unavailable until schema-aware parsing is implemented and validated.

See ChanduNet/docs/BRAVE_CONNECTION_FIX_1.0.1.md and ChanduNet/docs/REMEDIATION_STATUS.md for detailed changes and unresolved work.
