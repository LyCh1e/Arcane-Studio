# Agent Studio

A desktop app for building teams of Claude agents and watching them work in a 2D startup office.

![HQ office with a team at work](docs/screenshot-hq.png)

- **The office.** Each office has a work area with 8 desks, a glass meeting room, a
  recreation area (arcade, ping pong, coffee bar) and a rest area (sofa, bookshelf,
  beanbags). Agents walk between them: to the meeting room to plan, the whiteboard to
  sketch, the bookshelf to research, and off on short breaks when they're idle.
- **Hire agents.** Pick a role, a look and instructions, then drag skills from the
  **Arcane Index** library into the agent's loadout (up to 8). You can also drag a skill
  straight onto an agent's desk.
- **Managers.** A Manager plans the office's project in the meeting room, then hands each
  teammate their part. Leave the manager's task empty to plan the office project.
  When the project needs a role nobody on the team covers, the manager hires someone into a
  free desk (up to 3 per plan); the new hire walks in from the meeting room and gets their
  assignment. Untick "Can hire teammates" on a manager to turn this off.
- **A model per agent.** Choose each agent's model (Opus, Sonnet or Haiku 5.5) and effort
  when you hire or edit them. People a manager hires use the manager's model.
- **Tasks, hand-offs and chat.** Give an agent a task or chat with it. A finished task can
  be passed to a teammate automatically; you see a paper plane fly between desks.
- **More offices.** Click **+ New office** to open up to 4 offices, each with its own
  project and team.
- **Connected offices.** In an office's card, tick the offices that are working on other
  parts of the same project. Connected offices work in parallel and:
  - see each other's project and latest results,
  - can hand work to each other (the plane leaves through the door at the bottom of the
    corridor),
  - share managers: a manager can assign work to agents in any connected office.
  **Kick off all connected offices** starts every connected manager at once.

## Run it

Double-click `agent-studio.exe`. Nothing to install.

Windows may show a SmartScreen warning because the file isn't signed. Click
**More info**, then **Run anyway**.

## Connect Claude

Without a key the app runs in **demo mode**: every result is clearly marked as canned demo text.

To use Claude, open **Settings** and paste an Anthropic API key from
console.anthropic.com. You can also set the `ANTHROPIC_API_KEY` environment variable
instead. The key in Settings is saved in plain text in the app's data file.

- **Model and effort:** set per agent in the hire and edit dialog. Opus 5.5 and medium
  effort by default.
- **Web search:** agents with "Web search" ticked can search the web; the sources they used are listed under the result.

## Full skill text

The app ships with the name and description of all 51 Arcane Index skills. To give agents the
**full** SKILL.md text, clone the repo and point Settings → Skills folder at its `skills`
folder, or click **Find it**:

```
git clone https://github.com/LyCh1e/Arcane-Index
```

## Where data lives

`%APPDATA%\AgentStudio\state.json` holds your offices, agents, their results, chats and
settings. Data from the earlier version still loads: existing agents move into the HQ office.

## Build from source

You need Rust 1.85 or newer.

```
cargo build --release
```

To cross-compile the Windows build from Linux, install `mingw-w64`, then run:

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Font: Inter, under the SIL Open Font License (see `assets/`).

## Web prototype

`web-prototype/index.html` is the earlier single-page browser version this app grew out of.
