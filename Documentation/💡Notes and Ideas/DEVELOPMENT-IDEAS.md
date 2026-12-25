# Development ideas in PLUGIN.MACHINE

← [Notes and Ideas](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

These are directions that the code and its history show. This page holds no to-do list. Roadmap items live only in the monorepo `roadmap.htm`.

## Decide without I/O

`plan.rs` turns a command into a plan with no side effect. Each verb and each refusal is a unit test, and no test powers a computer.

## Test the safety as an assembly

`tests/operator_acl.rs` starts a private broker with the shipped ACL and proves that an anonymous command is never heard.

## The same binary in two places

In a container the agent can only reach outward. On the host, under systemd, it can act. One code base serves both.

## One place on the bus for each machine

The command uses the address of the probe of PLUGIN.DESKTOP_MONITOR. A machine does not get a second mailbox.

*Part of APK.audio. MIT Licence.*
