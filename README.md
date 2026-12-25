# Agent Studio

A desktop app for building teams of AI agents, wiring them together like a flow diagram, and
watching the work move from one to the next.
Agents can run on Claude, GPT, Gemini, Grok or a local Ollama model.

![Two connected rooms of agents on the canvas, one at work](docs/screenshot-hq.png)

## What it does

- **Results in the format you need.** Word, PDF, Excel, CSV, web pages, Markdown or a code
  file in any of 50+ languages, picked per agent or per task.
- **A flow-diagram canvas.** Each agent is a small card: an animated pixel penguin in its own
  hat, eyewear and scarf, holding something for the job, plus what it's doing and
  a progress bar. Drag from one agent to another to pass work along, and from one room to
  another to connect them. Rooms (offices) are frames around their agents.
- **Message every office at once.** The message bar at the bottom sends a task to one office,
  one agent or all offices. Managers plan and hand out the work, and replies come back in the bar.
- **A second brain.** Connect your notes (an Obsidian vault or any folder of
  Markdown files). Agents look up the notes that match their task and say which ones they used.
- **Agents with roles, skills and their own model.** Hire researchers, writers, editors,
  coders, designers and more. Give each instructions, skills from your own library, and a
  provider and model.
- **Managers who plan, delegate and hire.** A manager splits the office's project into parts,
  hands them out, and hires a teammate when a role is missing.
- **Several offices, connected.** Up to 4 offices, each with its own project. Connected offices
  work in parallel on different parts of the same project and share their work.
- **A shared project folder.** Link a folder to an office and its agents read the files in it
  and update the same files, with every earlier version kept and an Undo for each task.

## User guide

### 1. Install and start

Download `AgentStudio-windows.zip`, unzip it, and double-click `agent-studio.exe`. Nothing else
to install. Your **Skills** and **Outputs** folders are created right next to the program, in the
folder you unzipped, so they're easy to find.

Windows may show a SmartScreen warning because the file isn't signed. Click **More info**, then
**Run anyway**.

### 2. Connect a provider

Until a provider is set up, the app runs in **demo mode**: agents go through their steps and reply with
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

The big area on the left is the **canvas**. Each office (room) is a frame with its name at the
top, and every agent in it is a card showing its icon, what it's doing and a progress bar.

- **Move things.** Drag a card to move an agent; drag a room's name to move the whole room.
  Agents you haven't moved line up left to right in the order work flows between them.
- **Pan and zoom.** Drag the empty background to pan, and scroll to zoom. **Fit** (bottom
  right) brings every room back into view and keeps them there as they grow.
- **Select.** Click a card to open that agent in the panel on the right; click a room's name to
  make it the current office.

The panel on the right opens on the **Team** tab with the office card at the top.

1. Click the office name to rename it.
2. Write the **Project**: what this office is working on. Every agent in the office sees it.

Short on time? **Starter crew** hires a manager, researcher, writer and editor, wired to pass
work along, and fills in a sample project.

**Dark mode:** the moon button in the top bar switches to dark mode (the sun switches back).
Settings also has **Appearance**: Light, Dark, or Same as system. Your choice is remembered.

### 5. Hire agents

Click **+ Hire agent**, a **Quick hire** role, or the **+** in a room's header. In the hire dialog:

- **Name, Role and Instructions.** Picking a role fills in sensible instructions and skills;
  edit them freely.
- **Penguin.** Every agent is a pixel-art penguin. Pick its **Hat** (top hat, cap, beanie,
  crown, party hat, chef hat, wizard hat, headphones, hard hat or beret), **Eyewear** (round
  glasses, sunglasses, monocle, visor or eye patch), what it's **Holding** (coffee, pencil, book,
  laptop, magnifier, wrench, paintbrush or clipboard) and its **Scarf colour**. Each role starts
  with its own outfit, such as a crown for managers and a magnifier for researchers. The preview
  plays through the moods the penguin shows on the canvas.
- **Skills.** Drag skills from the library into the **Loadout** (up to 8), or double-click
  one. You can also drag a skill onto an agent's card on the canvas later.
- **Provider and Model.** Where this agent's model runs. Each agent can use a different one,
  for example a Claude manager with a local Ollama writer.
- **Effort** (Claude only). Higher effort thinks longer and costs more. Medium suits most work.
- **Search the web** (Claude only). The agent may search the web; sources are listed under its
  result.
- **Can hire teammates** (managers only). See [Managers](#7-managers).

To change an agent later, select it and press **Edit agent and skills**. **Let go** removes it;
an **Undo** button appears in the top bar for a few seconds.

### 6. Give work

Select an agent by clicking its card on the canvas or in the Team tab.

- **Task tab.** Write a task and press **Start work**. The agent's card shows it reading the
  brief, thinking and writing, and its progress bar fills as it goes. The result appears below,
  with **Copy**.
- **Hand-offs.** Drag from the dot on the right of an agent's card to another agent. Arrows run
  in straight lines with right-angle turns, from the right of one card into the left of the next. The arrow
  means: when this one finishes, its work goes to that one, who starts on it automatically. A
  dot travels along the arrow when it does. One agent can feed several others, and work from
  several teammates that arrives together is read together. Hover an arrow and click **×** to
  remove it. "When done, pass the result to" in the Task tab does the same from a list.
- **Chat tab.** Talk to the agent about its work. Chats don't produce output files.
- **Message bar.** To give work to many agents at once, use the bar at the bottom of the window
  (see [Message every office](#9-message-every-office)).

The card's status line and icon show what the agent is doing:

| Penguin | Means |
| --- | --- |
| Standing, blinking now and then | Idle, ready for a task |
| Hopping and flapping, glancing around, gold sparks circling | Working: Reading, Thinking, Planning, Writing or Ingesting |
| Pale, with dots above | Up next (waiting for the current task to finish), or **Paused** |
| Happy eyes and blush, green check | Done |
| X eyes, red mark | **Needs attention**: something went wrong; the reason is in the result box |

#### Start, pause and continue a room

Each room's header has a button that runs the whole room:

- **Start** begins the room's work. If the room has a manager, the manager plans the project and
  hands out the parts. If not, every agent with a task that isn't waiting on an arrow starts,
  and the arrows carry the work on from there.
- **Pause** appears while anything in the room is working or queued. Running tasks stop, and
  work that arrives while paused waits. The penguins go pale and their cards say Paused.
- **Continue** picks up where the room left off: paused tasks start again from the top, and
  waiting work goes through. Chats with an agent still work while its room is paused.

### 7. Managers

A manager turns the office project into work for the team.

1. Hire a **Manager** and write the office **Project**.
2. Press **Start** in the room's header (or **Kick off with [name]** in the office card, or
   **Plan and delegate** with the manager's task left empty).
3. The manager plans, then sends each teammate their part. Each
   teammate's task is filled in from the plan, and they start.

If the project needs a role nobody on the team covers, the manager **hires** someone into the
room (at most 3 per plan, and up to 8 agents a room). The new hire's card appears with "Just
joined", and they get their assignment. New hires use the manager's provider and model. Untick **Can hire teammates**
on the manager to stop this.

### 8. More offices, and connecting them

Click **+ New office** (up to 4). Each office has its own project, team and colour, shown as tabs
in the top bar.

To have offices work on different parts of the same project, drag from the dot at the right of
one room's header to another room. A dashed line joins them. (Ticking the other offices under
**Connected offices** in the office card does the same.) Drawing a hand-off arrow between agents
in two rooms connects the rooms too. Connected offices:

- see each other's project and latest results,
- can hand work to each other,
- share managers: a manager can assign work to agents in any connected office.

**Kick off all connected offices** starts every connected manager at once. **Latest from
connected offices** shows their newest results; click one to jump there.

### 9. Message every office

The **Message** bar runs along the bottom of the canvas. Click **Messages** (the chat
bubble in the top bar) or click in the bar, pick who it goes to, type the task and press Enter
or **Send**:

- **All offices**: every office gets it.
- **One office**: just that office.
- **One agent**: just that agent, like pressing Start work in its Task tab.

In an office with a **manager**, the message goes to the manager, who plans the work and hands
each teammate their part. In an office **without a manager**, every agent there gets the message
and does the part that fits their role. Agents that are busy pick it up when they finish.

Replies appear in the bar as each agent finishes; managers reply with their plan. **Open** next
to a reply jumps to that agent's full result. While the history is hidden, a red badge on the
Messages button counts new replies.

To get the bar out of the way, press the arrow at its right end. It folds into a slim strip
that still shows how many new replies came in; click the strip or the **Messages** button to
open it again. The app remembers whether it was folded. **History** shows or hides the conversation, and
the message history is kept between sessions.

### 10. Second brain

Press **Second brain** at the bottom right of the canvas to connect a **second brain**: a
folder of your notes, such as an Obsidian vault, a Logseq graph, or any folder of Markdown
(`.md`) or text files.

1. Press **Second brain**, then **Connect a folder** and pick your notes folder.
2. The app reads the notes (hidden folders such as `.obsidian` and `.git` are skipped) and
   shows how many it found. A dot on the **Second brain** button means one is connected.
3. From then on, before each task an agent finds the notes that best match the task and uses
   them in its work. The notes it used are listed under the
   result as **Note: ...**; click one to read it.

When an agent is adding to the second brain (the task mentions `/wiki-ingest` or
`/autoresearch`, or the agent has a skill with one of those names), its card reads
**Ingesting**. The app itself doesn't write to your notes; any
writing is done by the agent's skill or tools.

Use **Try a search** in the Second brain window to see which notes an agent would pick for a task.
**Read again** picks up notes you've added or changed. To keep one agent out of your notes,
untick **Look things up in the second brain** in its settings.

Your notes are only read, never changed, and stay on your computer. The parts an agent uses are
sent to its provider along with the task.

### 11. Project folder

The first time you give an office a task, the app asks where that office should keep its
work:

- **Link a folder**: use a folder you already have, such as an existing project.
- **Create a new folder**: pick where it goes; it's named after the office's project.
- **Not now**: results go to the Outputs folder as new files, as before.

You can link, change, open or unlink the folder any time under **Project folder** in the office
card (Team tab). Each office can have its own folder.

With a project folder, agents work on the same files instead of making new ones:

- Before each task an agent gets the list of files in the folder and the contents of the ones
  that matter most: files the task names, files it changed last time, then the newest.
  Subscription agents (Claude Code, Codex, Gemini CLI) also run inside the folder, so they can
  read more of it themselves.
- An agent hands back each file it creates or changes, named with its path. The app writes it
  into the folder, replacing the old version. A task like "Raise the latte price in menu.md"
  updates `menu.md` itself.
- A reply that doesn't name any file is saved as `<task>.<format>`, so running the same task
  again updates that file. A manager's plan isn't saved as a file.
- Before a file is replaced, its old version is copied to the hidden `.agentstudio\history`
  folder inside the project (the last 10 versions of each file). Under the agent's result,
  **Undo** puts back every file that task changed and removes the ones it created.
- If you or another agent change a file while an agent is working on it, your version stays and
  the agent's is saved next to it as `name (Ada's version).ext`.
- Agents can only write inside the folder: paths that point outside it, or into `.git`, are
  refused. Demo runs never write to it.
- Word, PDF and Excel files are made from Markdown, which the app keeps in
  `.agentstudio\sources` so agents can edit the content later. If you edit one of those files
  in Word or Excel, agents are told their copy may be out of date.

The **Files** tab shows the project folder's files, newest first, and who last changed each one.

### 12. File formats

Every finished task is saved as a file. Pick the type under **Result file** when you hire or
edit an agent:

- **Documents and data**: Markdown (`.md`, the default), plain text (`.txt`), web page
  (`.html`), Word (`.docx`), PDF (`.pdf`), CSV (`.csv`) and Excel (`.xlsx`). For Word, PDF and
  web pages the agent writes headings, lists and tables, and the app lays them out. For CSV and
  Excel, each table in the reply becomes the sheet (Excel gets one sheet per table).
- **Code**: Python, JavaScript, TypeScript, JSX/TSX, CSS, Sass, Vue, Rust, Go, Java, Kotlin,
  Swift, C, C++, C#, F#, Visual Basic, Ruby, PHP, Perl, Lua, R, Julia, Dart, Scala, Haskell,
  Elixir, Erlang, Clojure, OCaml, Zig, Nim, Objective-C, Assembly, Solidity, GDScript, shell,
  PowerShell, batch, SQL, JSON, YAML, TOML, XML, INI, SVG, LaTeX, Dockerfile, Terraform, GraphQL,
  Protocol Buffers and Jupyter notebooks. The agent replies with the whole file and the app
  saves the code itself.

A single task can ask for something else: "Write the launch plan **as a PDF**", "Export the
prices **to Excel**" or "Write a scraper **in Python**" saves that task in that format.

Code blocks in a reply are also saved as their own files with the right extension. An agent can
name a file by putting the name on the block's first line (```` ```report.csv ````); a block named
`.docx`, `.pdf` or `.xlsx` is turned into that kind of file. Word, PDF and Excel files open in
their own apps: press **Open** in the viewer.

Without a project folder, the **Files** tab shows the Outputs folder, newest first. Click one to read it in the app, then:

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
| Skill library | `Skills`, next to `agent-studio.exe` |
| Outputs | `Outputs`, next to `agent-studio.exe` |
| Folder the subscription tools run in | `%APPDATA%\AgentStudio\Workspace` |

Skills and Outputs sit next to the program so they're easy to find. If you build from source,
they're in the project folder instead. If the program's folder can't be written to (for example
under Program Files), they fall back to `%APPDATA%\AgentStudio\Skills` and
`Documents\Agent Studio\Outputs`. Your settings and keys stay in `%APPDATA%`, so the program's
folder holds nothing secret.

The first time a new version starts, it copies your skills and outputs from the old folders
(`%APPDATA%\AgentStudio\Skills` and `Documents\Agent Studio\Outputs`) to the new ones. The
old folders are left alone; delete them once you've checked everything moved.

Data from earlier versions still loads: agents keep their work, and agents from before offices
existed move into HQ.

## Build from source

On Windows, double-click **`build.bat`** in the project folder. It checks for Rust (and offers
to install it with winget if it's missing), builds the app, tells you where the program is
(`target\release\agent-studio.exe`), and offers to start it. It also makes
`dist\AgentStudio-windows.zip` to share: an `AgentStudio` folder with the app, this README and
the license. Your own skills, outputs and settings are never put in the zip. Run `build.bat run` from a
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
