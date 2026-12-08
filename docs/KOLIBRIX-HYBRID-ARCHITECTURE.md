# KolibriX Hybrid PC — Legacy Experiment

> This document describes the retained Linux-based experiment only. It is not
> the architecture of KolibriX Nano or KolibriX Native Desktop.

The hybrid branch is kept for reference and compatibility experiments. The
native KolibriX product is developed on kolibrix-rust.

## Scope of the legacy experiment

This branch uses an Ubuntu/Lubuntu-based Linux kernel and userspace. It may be
useful as a temporary development environment, but its desktop and root
filesystem are not copied into the native editions.

The only Lubuntu feature selected as a design reference for native KolibriX
is the command-line experience: familiar shell workflow, conventions and
command names. Native KolibriX will implement its own command interpreter
and native commands in Rust.

## Why Linux commands need compatibility

Lubuntu command-line programs are Linux executables. They depend on Linux
system calls, process semantics, libraries and filesystem conventions. They
cannot simply be copied into a native Rust kernel and expected to run.

A future Linux compatibility layer may support selected Linux programs, but
it is optional and is not part of the Nano size budget.

## Preservation

- Keep this branch separate from kolibrix-rust.
- Do not merge Ubuntu packages into the native image.
- Do not delete this experiment; retain it for reference.
- Native architecture and size budgets are documented in
  KOLIBRIX-NATIVE-ARCHITECTURE.md.
