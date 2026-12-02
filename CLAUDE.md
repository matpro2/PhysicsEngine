# CLAUDE.md: instructions for Claude Code

This file is read automatically at the start of each session. It describes the project, the working rules and the useful commands. Keep it short and up to date.

## The project

Native desktop application that displays the 17 fundamental particles, their antiparticles and their raw parameters, as an index of tiles with a details panel, in a 2D window.

The goal, the data and the architecture are described in `DESIGN.md`. Read it before starting a task.

## Stack

- Language: **Rust** (2024 edition)
- User interface: **eframe / egui**, OpenGL rendering (`glow`), the only allowed dependency
- Target platform: Windows first, the code must stay portable

## Commands

- Run: `cargo run`
- Check without a full build: `cargo check`
- Tests: `cargo test`
- Formatting: `cargo fmt`
- Lint: `cargo clippy -- -D warnings`

Run `cargo check` and `cargo test` after each change before saying it is done.

## Code structure

```
src/
├── lib.rs         # library: the data, with no dependency on eframe
├── particles/     # types, constants, species table, antiparticles, flavor, color, filter, text formatting, tests
├── hadrons/       # combinations of quarks, minimal content, meson, baryon and multiquark states, limits, tests
├── main.rs        # entry point, opens the window
└── ui/            # egui display: navigation, sections, tile, index, details, selection, text, style
```

`ui/` and `hadrons/` read `particles/`, never the other way around. Colors, sizes and spacing are in `src/ui/style.rs`.

Keep modules small and focused. A file over about 300 lines should probably be split.

## Working rules

1. **One task at a time.** Do not add features that were not requested and do not plan what comes next.
2. **Data separate from display.** Particle properties (charge, mass…) live in data tables, not hard-coded in the logic.
3. **Comment the "why", not the "what".** The code must be readable by a Rust beginner: avoid obscure tricks.
4. **Physical constants** are in a dedicated module, with their unit in a comment (e.g. `MASS_UP_EV: f64 = 2.16e6; // eV/c²`).
5. **No dependency added without asking.** Ask first if a library is needed.
6. **Explain important choices** in one or two sentences in the end-of-task message, especially when they affect the architecture.
7. **Do not commit or push** unless I ask you to.
8. No arbitrary label or name: every term must be scientific and sourced in NOMENCLATURE.md.
9. All code, comments, UI text, documentation and commit messages are in English.
10. Chat replies to the user are in French.

## Definition of "done"

A task is done when:
- `cargo check` and `cargo test` pass without errors;
- the expected behavior is described in the final message (what I should see on screen);
- nothing else was changed outside the task.

## What I want in replies

- In **French** (rule 10).
- Concise: what was done and what I need to check.
- If a decision is not clear in `DESIGN.md`, ask before coding rather than making something up.
