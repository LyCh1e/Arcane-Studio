# Agent Studio

A desktop app for building teams of AI agents and watching them work in a 2D startup office.
Agents can run on Claude, GPT, Gemini, Grok or a local Ollama model.

![HQ office with a team at work](docs/screenshot-hq.png)

## What it does

- **A small office for your agents.** Each office has a work area with 8 desks, a glass meeting
  room, a recreation area (arcade, ping pong, coffee bar) and a rest area (sofa, bookshelf,
  beanbags). Agents walk between them as they work and take breaks when they're idle.
- **Agents with roles, skills and their own model.** Hire researchers, writers, editors,
  coders, designers and more. Give each instructions, skills from your own library, and a
  provider and model.
- **Managers who plan, delegate and hire.** A manager splits the office's project into parts,
  hands them out, and hires a teammate when a role is missing.
- **Several offices, connected.** Up to 4 offices, each with its own project. Connected offices
  work in parallel on different parts of the same project and share their work.
- **Every result saved.** Finished work lands in the Outputs tab as files you can read in the
  app, open, or save to your Downloads folder.

## User guide

### 1. Install and start

Download `AgentStudio-windows.zip`, unzip it, and double-click `agent-studio.exe`. Nothing else
to install.

Windows may show a SmartScreen warning because the file isn't signed. Click **More info**, then
**Run anyway**.

### 2. Connect a provider

Until a provider is set up, the app runs in **demo mode**: agents move around and reply with
canned text marked "demo", so you can try everything without a key. You can connect a provider
with an API key, or with a subscription you already have (see below).

Open **Settings** (top right). Under **Providers**:

| Provider | What to enter | Where to get it |
| --- | --- | --- |
| Anthropic (Claude) | API key | console.anthropic.com |
| OpenAI (GPT) | API key | platform.openai.com |
| Google Gemini | API key | aistudio.google.com |
| xAI (Grok) | API key | console.x.ai |
| Ollama (local) | Address, if not the default `http://localhost:11434/v1` | ollama.com, then run a model |

After entering a key, press **Load models**. The app asks the provider which models you can use
and lists them in the hire dialog. Claude models are built in, so Anthropic has no button.
Ollama needs no key; start Ollama first, then press Load models.

An empty key falls back to the provider's environment variable: `ANTHROPIC_API_KEY`,
`OPENAI_API_KEY`, `GEMINI_API_KEY` or `XAI_API_KEY`.

Keys are saved in plain text in the app's data file (see [Where your files are](#where-your-files-are)).
Don't share that file.

#### Use a subscription instead of an API key

If you already pay for Claude, ChatGPT or Gemini, you can use that plan instead of an API key.
These providers run the provider's official command-line tool on your computer. That tool signs
in with your account, so the app never sees a password or key.

| Provider in the app | Plan it uses | Install | Sign in once |
| --- | --- | --- | --- |
| Claude (subscription) | Claude Pro or Max | Claude Code, from claude.com/product/claude-code | run `claude` in a terminal and sign in |
| ChatGPT (subscription) | ChatGPT Plus, Pro, Team | `npm install -g @openai/codex` | run `codex` and choose Sign in with ChatGPT |
| Gemini (Google account) | Google account (free tier or Google AI plan) | `npm install -g @google/gemini-cli` | run `gemini` and choose Sign in with Google |

After installing, press **Check again** next to the provider in Settings. It should say
"Found ... no key needed". Then pick that provider when you hire or edit an agent.
For Claude (subscription) you pick a Claude model. For the other two, leave Model empty
to use the tool's default, or type a model name.

Things to know:

- Each agent's work counts toward your plan's usage limits, and a busy office uses them up faster.
- Replies arrive in larger chunks than with an API key.
- Web search and effort settings apply to the Anthropic API only.
- The tools run in an empty `Workspace` folder in the app's data folder. Codex runs read-only and
  Claude Code runs with its editing and shell tools turned off, so agents only write text.
- xAI has no official tool that uses a SuperGrok plan, so Grok needs an API key.
- Check each provider's terms if you're unsure how your plan may be used.
- Everyone who uses the app signs in with their own account. Don't share your sign-in.

### 3. Build your skill library

A skill is a Markdown file, usually named `SKILL.md`, with instructions an agent should follow
(for example, how to critique an argument or how to write in a house style). The app starts with
an empty library; you add your own.

Open the **Skills** tab in the right-hand panel, then either:

- press **Add skill files** and pick one or more `.md` files,
- press **Add a folder** to add every `SKILL.md` inside a folder (and its subfolders), or
- drop files or folders anywhere on the app window.

Skills are copied into the app, so the originals can move. If a skill's frontmatter has `name:`,
`description:` or `category:`, the app uses them:

```
---
name: critique
description: Finds the weak points in an argument.
category: Thinking
---
Instructions for the agent go here.
```

In the Skills tab you can **View** a skill, see which agents use it, and **Remove** it.

### 4. Set up your office

The panel on the right opens on the **Team** tab with the office card at the top.

1. Click the office name to rename it.
2. Write the **Project**: what this office is working on. Every agent in the office sees it.

Short on time? **Starter crew** hires a manager, researcher, writer and editor, wired to pass
work along, and fills in a sample project.

### 5. Hire agents

Click **+ Hire agent**, a **Quick hire** role, or an empty desk. In the hire dialog:

- **Name, Role and Instructions.** Picking a role fills in sensible instructions and skills;
  edit them freely.
- **Look.** Top, skin, hair and glasses, previewed at the desk.
- **Skills.** Drag skills from the library into the **Loadout** (up to 8), or double-click
  one. You can also drag a skill onto an agent's desk later.
- **Provider and Model.** Where this agent's model runs. Each agent can use a different one,
  for example a Claude manager with a local Ollama writer.
- **Effort** (Claude only). Higher effort thinks longer and costs more. Medium suits most work.
- **Search the web** (Claude only). The agent may search the web; sources are listed under its
  result.
- **Can hire teammates** (managers only). See [Managers](#7-managers).

To change an agent later, select it and press **Edit agent and skills**. **Let go** removes it;
an **Undo** button appears in the top bar for a few seconds.

### 6. Give work

Select an agent by clicking its desk or its card in the Team tab.

- **Task tab.** Write a task and press **Start work**. You'll see the agent read the brief,
  walk to where it works (library, whiteboard or meeting room), think and write. The result
  appears below, with **Copy**.
- **Hand-offs.** "When done, pass the result to" sends the finished work to a teammate, who
  starts on it automatically. A paper plane flies between their desks.
- **Chat tab.** Talk to the agent about its work. Chats don't produce output files.

The status chip shows what the agent is doing, such as Reading, Thinking, Writing, On a break
or Done. **Needs attention** means something went wrong; the reason is in the result box.

### 7. Managers

A manager turns the office project into work for the team.

1. Hire a **Manager** and write the office **Project**.
2. Leave the manager's task empty and press **Plan and delegate**, or **Kick off with
   [name]** in the office card.
3. The manager plans in the meeting room, then sends each teammate their part. Each
   teammate's task is filled in from the plan, and they start.

If the project needs a role nobody on the team covers, the manager **hires** someone into a free
desk (at most 3 per plan). The new hire walks in from the meeting room, says hello, and gets
their assignment. New hires use the manager's provider and model. Untick **Can hire teammates**
on the manager to stop this.

### 8. More offices, and connecting them

Click **+ New office** (up to 4). Each office has its own project, team and colour, shown as tabs
in the top bar.

To have offices work on different parts of the same project, open an office's card and tick the
other offices under **Connected offices**. Connected offices:

- see each other's project and latest results,
- can hand work to each other (the plane leaves through the door at the bottom of the
  corridor, and the door sign lights up),
- share managers: a manager can assign work to agents in any connected office.

**Kick off all connected offices** starts every connected manager at once. **Latest from
connected offices** shows their newest results; click one to jump there.

### 9. Outputs

Every finished task is saved as a file. Code blocks in a reply (HTML, Python and so on) are also
saved as their own files with the right extension.

Open the **Outputs** tab to see them, newest first. Click one to read it in the app, then:

- **Open**: open it with its default program (a browser for `.html`, for example),
- **Show in folder**: open File Explorer with the file selected,
- **Save to Downloads**: put a copy in your Downloads folder,
- **Copy text**.

**Open folder** at the top of the tab opens the whole outputs folder. Under an agent's result,
**Saved to Outputs** links straight to its files.

### Troubleshooting

- **Everything says "demo".** No provider is set up for that agent. Add its key in Settings
  (and press Load models for Ollama), or switch the agent to a provider you have set up.
- **"rejected the API key".** Check the key in Settings for that provider.
- **"doesn't know this model".** Pick another model in the agent's settings. Press Load
  models to refresh the list.
- **"Can't reach Ollama".** Start Ollama, check the address in Settings, then press Load
  models.
- **A subscription provider says "not installed".** Install its tool, open a new terminal to
  check that `claude`, `codex` or `gemini` runs there, then press Check again in Settings.
  If you just installed it, restart Agent Studio so it sees the updated PATH.
- **"didn't reply" from a subscription provider.** Usually you haven't signed in yet. Run the
  tool once in a terminal and sign in, then try again. The message includes the tool's own error.

## Where your files are

| What | Where |
| --- | --- |
| Offices, agents, results, chats, settings and keys | `%APPDATA%\AgentStudio\state.json` |
| Skill library | `%APPDATA%\AgentStudio\Skills` |
| Outputs | `Documents\Agent Studio\Outputs` |
| Folder the subscription tools run in | `%APPDATA%\AgentStudio\Workspace` |

Data from earlier versions still loads: agents keep their work, and agents from before offices
existed move into HQ.

## Build from source

On Windows, double-click **`build.bat`** in the project folder. It checks for Rust (and offers
to install it with winget if it's missing), builds the app, tells you where the program is
(`target\release\agent-studio.exe`), and offers to start it. Run `build.bat run` from a
terminal to build and start without the question.

Prefer PowerShell? Run **`.\build.ps1`** from the project folder (add `-Run` to start the app
afterwards). If PowerShell says running scripts is disabled, use
`powershell -ExecutionPolicy Bypass -File .\build.ps1`.

Rust on Windows also needs Microsoft's C++ build tools: install "Build Tools for Visual Studio"
with **Desktop development with C++** ticked. The Rust installer usually offers to do this.

To build by hand instead, run this in the project folder (not in `src`), with Rust 1.85 or newer:

```
cargo build --release
```

To cross-compile the Windows build from Linux, install `mingw-w64`, then run:

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## License

Agent Studio is released under the [MIT License](LICENSE). The bundled Inter font is under the
SIL Open Font License (see `assets/OFL-Inter.txt`).
