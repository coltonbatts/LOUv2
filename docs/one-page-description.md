# LOU: One-Page Product Description

## Overview
LOU is a local-first desktop app for developers who need to get back into a codebase quickly. It lets a user add trusted workspace folders, scan them locally, detect what changed between scans, search indexed file content, preview files in place, and generate a deterministic workspace summary that works like a resume card for the project.

The product is designed for a common workflow problem: developers regularly bounce between multiple repositories, client projects, prototypes, and half-finished ideas. When they come back to a workspace after a few hours or a few weeks, they need a fast answer to three questions:

1. What is this project?
2. What changed recently?
3. Where should I start working again?

LOU answers those questions without requiring a remote service, cloud sync, or external AI dependency.

## Core Value
LOU reduces restart time for software projects.

Instead of reopening a repo and manually checking Git status, browsing folders, and searching files one by one, the user gets a compact local snapshot of the workspace:

- detected project markers such as `.git`, `package.json`, `Cargo.toml`, `pyproject.toml`, and `README.md`
- file and folder counts
- recent files
- a shallow file tree snapshot
- scan history with added, removed, and modified counts
- a deterministic summary of the workspace
- a resume suggestion that points to the most active area of the project

## How It Works
The user starts by adding a trusted local folder. LOU immediately scans the workspace, stores metadata in a local SQLite database, and builds a local full-text index for supported text files. From there, the user can interact with the workspace through a simple command bar and card-based UI.

Current commands and actions include:

- `Summarize this workspace`
- `what changed`
- `find <query>`
- preview matching files before opening them
- open a file directly
- reveal a file in Finder

## Who It Is For
LOU is best suited for:

- solo developers managing several projects
- freelancers and contractors moving between client codebases
- startup engineers juggling product, experiments, and internal tools
- developers returning to older repositories and needing fast re-orientation

## Product Principles
- Local-first: workspace scanning, indexing, and summaries happen on-device.
- Trusted by default: users explicitly choose which folders LOU can inspect.
- Fast re-entry over deep IDE replacement: the goal is orientation and resumption, not full editing.
- Practical summaries: output should help a developer decide what to open next.

## Why It Matters
Most tools are built either for source control detail, full IDE workflows, or AI chat on top of a repo. LOU sits earlier in the workflow. It helps a developer regain context before they commit to deeper work. The product’s advantage is that it is lightweight, privacy-preserving, and centered on the restart moment rather than the full development lifecycle.

## Current Scope
Today, LOU is a desktop app with a React frontend and Rust/Tauri backend. It supports multiple trusted workspaces, local scan history, basic workspace health states, local lexical search through indexed content, and file preview for supported text files. Summary generation is deterministic and rule-based, which keeps the behavior fast, predictable, and fully local.

In short: LOU is a workspace re-entry tool for developers who need to remember what a project is, see what changed, and decide what to do next.
