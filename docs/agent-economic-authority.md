# Agent Economic Authority

## Status

Implemented as a local spec, schema, validator, and emitter-preservation surface.

No live payment behavior is implemented in v0.

## Purpose

MotherForge must eventually compile economic authority before any agent can spend, bill, refund, subscribe, renew, message a buyer, or change live commerce.

This is a policy and validator domain first. It is not a payment integration.

## Principle

No agent economic action without compiled authority and audit evidence.

## Authority Fields

An authority policy should define:

- action type
- allowed or denied state
- spend limit
- merchant or counterparty trust level
- allowed merchant/category scope
- human approval requirement
- audit requirement
- denial message
- failure behavior
- dispute evidence
- expiration or review cadence

## Validator Intent

Validators reject:

- economic action without authority policy
- spend permission without limit
- subscription or renewal without approval rule
- refund or payment mutation without audit
- merchant action without trust level
- outward message tied to commerce without approval boundary
- live payment rail configuration in v0

## v0 Boundary

MotherForge v0 may document and validate policy shapes.

MotherForge v0 must not:

- store cards
- hold funds
- act as merchant of record
- initiate payments
- issue refunds
- create subscriptions
- call payment APIs
- perform autonomous commerce

Payments remain an edge policy domain until the compiler/report/emitter spine is trustworthy.
