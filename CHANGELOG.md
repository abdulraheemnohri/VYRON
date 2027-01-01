# Changelog

All notable changes to VYRON are documented here.

## 0.14.1 — Bug-fix and verification update

- Prevent the formatter from silently deleting source comments: formatting now refuses files containing line comments until comment-preserving formatting is supported.
- Add CI smoke checks for the example project's syntax/import validation and execution.
- Correct the compiler roadmap's current checker scope formatting and clarify version history in the README.

## 0.14.0 — Initial static checker

- Add a conservative static checker for statically identifiable primitive binding and assignment types, typed return expressions, and boolean conditions.
- Run static checks before file execution and in the check command.

## 0.13.0 — Formatter

- Add deterministic token-based formatting and check-only mode.

Earlier milestones are summarized in the README.
