# KOY Agents changelog

What changed in each release of KOY Agents, its `koy-agents` command line and its SDK. Download a version from its
[release page](https://github.com/https-afliz-com/afliz-koy-agents-release/releases).

## [2.0.0] - 2026-12-09

### Added

- **Use cases say how risky they are, what they need from you, and how they last tested** — A use case's agents can be *low*, *medium* or *high* risk; the card in ＋ New › Use cases says so
- **Install a use case from a shared link** — A `koy-agents://usecase/<key>` link opens ＋ New on that use case, and nothing is added until you press Add
- **A use case can start when a file arrives** — A department file can say `When a file arrives in <folder>` for an agent or a workflow, as the app's own trigger does
- **YouTube without signing in to Google** — *Settings › Apps › YouTube* takes your own YouTube Data API key and your channel (@name or its address)
- **Other YouTube channels, read-only** — An agent that uses YouTube also reads up to 4 public channels whose youtube.com addresses are in its skill, 15 videos each, with either connection
- **App library (Settings › Apps › Library)** — Apps Afliz publishes without an app update, added only when you press *Get*; the apps built into KOY stay as they are
- **Library apps can do more than one simple request** — An app may come with a module that KOY downloads once, checks against Afliz's signature on every use, and runs with nothing from your computer: no files, no…

### Changed

- **Above the Free plan's limit, the extra agents and workflows pause** — When KOY Pro ends with more than Free runs (5 agents and 2 workflows; 3 and 1 without an account), the ones past the limit stop running, by hand, on a…

### Fixed

- **E-invoices in a batch come with their side and the VAT already added up — by code** — KOY finds your company (the one MST on every invoice of the batch) and marks each e-invoice a SALE or a PURCHASE, so a sale is no longer booked as a purchase
- **Proposed journal entries are checked by code, not only for balance** — Every entry in a result's Excel rows, tables or lists ("- Debit 156 Goods: 50,000,000") must balance; no account may sit on both sides of one entry; a sale…
- **Bank statements come read by code** — A CSV statement lists each line as money IN or OUT (so "Nợ / Có" on a statement is no longer read the wrong way round), and the same amount paid twice for…
- **KOY's VAT totals add up what's held and what isn't deductible** — so the Tax worksheet no longer sums them itself
- **Files dropped while KOY is starting up are no longer ignored** — In KOY's first minutes, a folder's first look counts files changed since KOY started as new
- **New files no longer wait silently behind a result you haven't checked** — When a workflow's new files are held because one of its steps waits for your check, KOY says so once — a notification, a toast and a log line — naming the…
- **A workflow you start yourself works from its tab's files** — Value and Decide (and any workflow started by hand) now gets the newest files of the folder its tab watches — the data room — instead of starting with none
- **Every step of a workflow started by a file reads the file itself** — Before, only the first step got the files dropped in the folder — in Accounting, the Map card — and the Bookkeeper, Bank Reconciliation, Adjusting Entries…
- **Vietnamese e-invoices come with what KOY checked, before a model reads them** — seller and buyer with their MST, the seller's MST against its check digit, how it was paid (cash or bank transfer), and whether the amounts add up and the…
- **A workflow whose first card is in other workflows too ran only that card** — An agent keeps one list of hand-offs for all its workflows, so a map card shared by several (the M&A Desk's Deal Map is in four) handed off only to the step…
- **Use case agents no longer make results up when they have nothing to work from** — Found in real runs of the departments with the example maps: *Contract First Pass* reviewed a contract that was never given (now it says there is no…
- **An agent whose skill you changed no longer repeats its old report** — Each run shows the agent its previous report; after a skill change it copied that report instead of following the new skill
- **An agent with Google Drive, Docs, Sheets or Slides that isn't connected is told it read nothing** — and not to describe documents it wasn't given
- **Agents get the dates 7, 30, 45 and 90 days from today** — with today's date, so "due in the next 45 days" is a comparison of dates
- **An agent set to Afliz AI Router runs on it** — KOY AI Router used to move such an agent to Claude Code or another provider of yours whenever it scored higher
- **KOY Pro ends on its licence's date also when the app stays open offline** — Until now the date was checked only at start and after a renewal, so an app left open without a connection kept KOY Pro
- Your account counts this computer once on **Devices & licences**, however often you sign in, update or reinstall, and together with KOY IDE 2 on it: signing…
- **Subtitle files are read when they arrive in a watched folder** — An agent or workflow that runs *When a file arrives* now gets the text of .srt and .vtt files, with their times, instead of only their names
- **News feeds give the article's address** — For Atom feeds whose items have both an id and a link, agents got the id

## [1.7.0] - 2026-12-02

### Added

- **KOY Lab: stock research on this computer, with KOY Pro** — A new app for agents, for Vietnamese listed companies, part of KOY Pro (a trial counts): on the Free plan its card says so, agents get no stock data and no…
- **Templates from Afliz under + New** — *+ New > Use cases* now lists ready-made departments Afliz publishes (a tab, its agents and a workflow), read at start and each time + New opens, so a new…
- **An agent can ask to use an MCP tool that changes things, and KOY runs it only after you check the result** — Until now agents could use only the read-only tools of your MCP servers
- **Templates from Afliz are part of KOY Pro, and shown on every plan** — *+ New > Use cases* lists every template from Afliz (Idea Check, Marketing Operations, Sales Desk, Second Opinion, Product Video, Stock Desk) on the Free…

## [1.6.4] - 2026-11-18

### Added

- **A scheduled run at Afliz AI Router's daily limit waits for it instead of failing** — When the router refuses a scheduled run because today's amount is used up, the agent runs once more just after the amount comes back (00:05 Vietnam time, or…
- **A report with nothing new says what was checked** — When a Teams chat or channel has no new messages, the report itself (not only the log) ends with KOY's own line: *Checked 18/11 00:00 – 09:26: 0 new…
- **Teams pictures are read** — A screenshot posted in a Teams message (a spreadsheet pasted as a picture, a photo of a delivery note) is read by the agent's AI before the run, so a…

### Fixed

- **Tables in Teams messages keep their rows and cells** — A table's cells used to run together ("VKYOTHUNG-005THÙNG NHỰA…pcs20.0"); now each row is a line with " | " between its cells
- **A quiet Teams channel says what Teams listed** — When a channel has nothing new, the activity log now gives what Teams listed and the time of its newest message, as it already did for chats

## [1.6.3] - 2026-11-17

### Fixed

- **The Assistant keeps a request that waits for a connection** — After *Connect Mail*, "đã kết nối" (connected) carries the request on: KOY checks the app itself, says so when it still isn't connected, and goes on to what…
- **A Connect button in the chat or on the map opens Settings › Apps at that app's card** — scrolled to and highlighted, with its first field (or its Connect button) ready, for every app, not just the top of the list
- **ERPNext: Test the connection says why it failed** — in the app's language: the name wasn't found (not on the office network), the company certificate isn't installed, the key or secret was refused, the public…

### Added

- **ERPNext › Company certificate** — for an office ERPNext behind its own certificate, the card fetches the company's root certificate from http://<server>/company-root-ca.crt (only a CA…

## [1.6.2] - 2026-11-17

### Added

- **Discussions & files on an agent's card** — the Teams discussions and Google files an agent reads now show as chips with their real names, instead of long links in its skill

### Changed

- **New agents' skills in the app's language** — an agent made from a template, or from the Assistant's chat, gets its skill in the language set in Settings (all 18 languages besides English)
- **A Teams summary run again the same day reads the whole day** — not only the minutes since the previous run

### Fixed

- **The chat's message box** — grows with what you type and wraps long sentences, instead of staying one cramped line (most visible on Windows)
- **"Go ahead" after an answer that promised a plan but made none** — now asks for the plan again, instead of the chat stalling
- **Settings › Apps › Microsoft Teams search** — no longer turns the window blank when results come in, and long discussion names fit
- **The Afliz AI Router limit message** — is translated like the rest of the log

## [1.6.1] - 2026-11-17

### Added

- **How long a reply takes, in the chat** — while the Assistant or an agent works on a reply, a counter next to *Thinking…* shows the seconds since you pressed Send (12s, 1m 05s, 1h 02m), so you can…
- **Browser tool (trial)** — Web Monitor agents can read web pages that need JavaScript (job boards, shops, dashboards), through…
- **Two new use cases** — ＋ New › Use cases in a development build; `departments/` in this repository: - **Second Opinion**: write a business decision on the Decision Brief card and…

### Fixed

- **Summarizing a Teams chat from the Assistant** — asking to summarize your Teams conversations without naming one no longer ends in "I didn't find a discussion like that"
- **Everything in the language you chose** — results, the automatic checks in the review, the Assistant's answers, its plans and buttons, the Activity log and notifications now follow Settings ›…
- **Connectors Afliz switched off are hidden** — they no longer show as "Switched off" cards in Settings › Apps, on the map, in the app and template pickers, or in what the Assistant offers

## [1.6.0] - 2026-11-16

### Added

- **Afliz AI Router with a seat from your organization** — when your KOY Pro comes from your organization, KOY Agents now uses the Afliz AI Router allowance your organization gives you, for the chat and for agent runs
- **Jump to the latest message** — scroll up in a chat and a round button appears at the bottom — click it to go back to the newest message
- **ERPNext changes you approve, as a card in the chat** — An agent connected to your organization's ERPNext through its Agent API (the `erpnext-mcp` server with an `erpa_` token from the portal's ERP agents page)…
- **Work platforms: Freelancer.com, Upwork and LinkedIn** — connected through your KOY account (Afliz's apps on them; Connect in Settings › Apps)
- **Job boards: Remote OK and Himalayas** — Two new apps that read remote software jobs from their free public listings (no account, nothing about you leaves the computer)

### Changed

- **No more Suggestions under a conversation** — the row of suggested messages above the chat box is gone
- **Settings › AI providers no longer lists every model under KOY AI Router** — with what's left of each: the router picks, and there was nothing to do with the list
- **No model to pick on the agent card while KOY AI Router is on** — the router chooses the model for each task, so the card's Model field only shows when you choose models yourself (Settings › AI providers)
- **A quieter Assistant header** — the labels that did nothing when clicked (reminders count, screen time today, the next event) are gone — the badge on the KOY mark still counts your…
- **The Assistant's chat opens full height** — from the top of the window to the bottom, on the right — no longer a small box beside the Assistant
- **Zoom and the minimap moved to the bottom left** — clear of the chat on the right
- **A shorter agent card** — the "AI" block of questions is gone from the card — tell the agent what you expect in its chat instead

### Fixed

- **The plan follows your account again on computers that once ran a development build** — data left by such a build kept a "demo" plan, so Settings › Account always showed Free with no organization, whatever your licence said
- **Far fewer keychain password prompts on macOS** — KOY Agents kept each sign-in and key as its own keychain item, and macOS asked for your password once per item — again after every update
- **One internal error no longer freezes the app** — if a command failed part-way while it held one of the app's shared locks, every later action failed too until KOY Agents was restarted

## [1.5.0] - 2026-11-08

### Added

- **YouTube app and the YouTube Publisher agent** — connect your channel in Settings › Apps with Google's sign-in

### Changed

- **Afliz AI Router is the default AI** — once you sign in, the chat and agents use Afliz AI Router with nothing to set up, within your plan's allowance
- **When Afliz AI Router's allowance is used up** — the chat shows Afliz AI Router's own message and when it's back, with **Upgrade** and **Use your own AI provider**
- Settings shows Afliz AI Router's models under their Afliz names
- **Afliz AI Router is turned on client by client** — Settings › AI providers now shows it as Active or Inactive

### Fixed

- **KOY Agents opens without waiting for the keychain** — if macOS asked for permission to read a saved key at start, for example after an update, the app stayed closed until you answered

### Added

- **The chat builds workflows on your own AI provider** — with a provider connected in Settings › AI providers, the Assistant understands plain words, plans agents and workflows, and waits for Go ahead, with no…
- **Groq as an AI provider** — save a Groq key in Settings › AI providers to run agents on GPT-OSS 120B and 20B
- **The chat says why it can't** — when KOY can't do what you ask, the Assistant says whether the reason is technical or privacy
- **Getting a Gemini or Groq key** — Settings › AI providers now says where to get a free key and how, with a link

### Fixed

- **Links are readable in the dark theme** — links such as “Get a free key” in Settings › AI providers were the browser's dark blue on a dark background
- **Local models no longer show "AI key missing"** — an agent on an Ollama model showed this warning on the map and on its card, though Ollama needs no key and the agent could run
- **Agents run on Afliz AI Router wherever the chat does** — on any plan, and agents saved on a provider with no key now move to the router instead of stopping with "No AI key"

### Changed

- **Current Gemini models** — Google Gemini now offers Gemini 3.8 Flash, 3.5 Flash-Lite and 4 Argon
- **Saving a key sets a usable default** — if your default model has no key, new agents now use the provider you just connected

### Security

- Security updates to the packages KOY Agents uses for spreadsheets, secure connections and app updates (zip, rustls, updater, and others)

## [1.4.0] - 2026-11-03

### Added

- **WordPress app and the WordPress Publisher agent** — connect your site in Settings › Apps with a username and an Application Password (kept in this computer's keychain)

### Fixed

- **Adding an agent to a workflow from the chat works, and no longer changes its schedule** — "Add Sales Recap to the Daily Brief workflow" now adds it
- **The chat keeps the time you ask for** — "every day at 7:30" and "every weekday at 9am" now run at those times, and any day of the week works
- **A test started from the chat reports back there** — when a run ends, the chat says it finished, is waiting for your check or failed and why, with a button for what to do next

## [1.3.0] - 2026-11-02

### Added

- **Send feedback** — Settings › General has a box to tell the KOY team what works, what doesn't and what you'd like
- **The monthly payroll into ERPNext, after your approval** — the ERPNext Importer takes a month's payroll (a ```koy-payroll hand-off: the ERPNext kit reads the payroll provider's email, its text or PDF, on your office…
- **Scanned invoices** — invoices the ERPNext kit reads from scans come as e-invoices do; KOY now also checks the seller's tax code against its check digit (a misread digit is…
- **Paddle sales into ERPNext, checked by the ERPNext Importer** — a hand-off with a ```koy-sales block (the ERPNext kit drops one hourly in the folder the Importer watches) becomes draft Sales Invoices to Paddle, the…
- **Files that arrive in a watched folder reach the ERPNext Importer** — e-invoice and Paddle hand-offs dropped there are matched against ERPNext like those from your other devices

### Changed

- **Signing in to your KOY ID ends on Afliz's page and brings KOY Agents back** — once the sign-in (or the two-step sign-in that People & devices asks for) has worked, the browser goes on to afliz.com's signed-in page instead of staying…
- **The ERPNext Importer checks invoices on your organization's own model** — the agent that checks every invoice before it goes into ERPNext runs on your organization's shared model through Afliz AI Router (switched on in the account…

## [1.2.0] - 2026-10-27

### Added

- **Zalo "Listen only"** — Settings › Apps › Zalo: KOY never replies in Zalo
- **Your Assistant can summarize your agents' work** — when it runs, it reads every agent — its tab, schedule and status, any error, and the result it made since the Assistant's previous report — so a skill like…
- **Give your Assistant your own skill and it runs on its AI model** — like any agent; with its built-in skill it still makes your daily plan on this computer, with no model
- **Microsoft Teams** — Settings › Apps: connect your work or school Microsoft account and agents read the Teams discussions their skill links to — read-only, KOY never posts in Teams

### Fixed

- **Microsoft Teams: a chat's new messages are no longer missed** — An agent summarizing a chat read nothing new after its first report, so it kept repeating the old summary
- **Microsoft Teams: a pasted link finds its discussion** — Pasting a Teams link (Copy link in Teams) in **Find a Teams discussion…** now shows that chat or channel by name, or says why you can't read it, instead of…

## [1.1.1] - 2026-10-23

### Changed

- **Two-step verification is your choice for your KOY ID, and needed only to share with people (P2P)** — Signing in (Settings › Account) and staying signed in no longer require it: a password-only KOY ID sign-in works for your account, KOY Pro and your…

### Security

- **Sharing with people still requires two-step verification** — Settings › People & devices › Turn on now signs in to KOY ID with two-step verification (if you're signed in already, KOY ID usually asks only for your…

## [1.1.0] - 2026-10-22

### Added

- **Binance app — market data and paper trading** — Settings › Apps › Binance: name the symbols to watch (e.g. BTCUSDT, ETHUSDT) and a paper account's starting cash
- **Connect by hand on the map** — drag an agent's dot onto another agent to pass it its result, or onto an app (or an app's dot onto an agent) to give the agent that app
- **The map shows how data moves** — lines end in arrows — into the agent for apps it reads, out of it for apps it writes to, both ways for the rest — and animate while an agent runs
- **Focus mode for an agent** — the expand button in the agent panel opens the whole agent in a large view — its full skill, settings, schedule and next run, apps, recent runs and latest…
- **Invoices into ERPNext, from another of your devices** — e-invoices collected on one device become draft invoices in ERPNext through the ERPNext Importer on another
- **People & devices works in this version** — KOY's credential issuer (issuer.afliz.com) and its key are built in, so devices can enrol and find each other on the same network
- **Your Afliz account, one click away** — Settings › Account has **Open your account**, which opens the Afliz account portal (KOY ID signs you in there), and **Manage billing** now goes to your…
- **People & devices: work with other people's agents, peer to peer** — Turn it on in Settings › People & devices by signing in to your **KOY ID**, with two-step verification
- **OpenAI-compatible model servers** — agents can run on any server with the OpenAI Chat Completions API — set the agent's model to `compatible:<model id>`
- **Afliz's shared models (Afliz employees only)** — signed in with an @afliz.com account, KOY Agents picks up the shared model Afliz switches on in the account portal, through Afliz AI Router: it sets it up…

### Changed

- **The agent panel** — the AI questions card folds away (KOY remembers it), the skill box opens tall enough for the skill and drags taller, and **Skill: collect invoices** appears…
- **Clearer wording** — in several languages for the new connect and map texts (Brazilian Portuguese throughout, the formal "Sie" in German, each language's usual words for…
- **Sign in with KOY ID** — Settings › Account signs you in with KOY ID (id.afliz.com, with a second factor) in your browser — the same account as before (your plan, trial and devices…
- **Signing out says what it signs out of** — Sign out (Settings › Account, the account menu) and *Sign out of KOY ID* (People & devices) ask first, and say that it signs you out of KOY ID everywhere in…

### Security

- **KOY ID sign-ins must include the second step** — KOY Agents now refuses a KOY ID ID token that doesn't say two-step verification was done (`acr` = `mfa`), on sign-in and when it refreshes the sign-in, and…
- **Signing out ends your KOY ID session, not just the sign-in on this computer** — KOY Agents now revokes its KOY ID sign-in at KOY ID when you sign out, so a copy of it stops working too

## [1.0.0] - 2026-10-16

### Added

- **KOY Pro is on sale** — Settings › Billing & plan: $10 a month or $100 a year, one subscription for KOY Agents and KOY IDE 2, paid on KOY's account page (Paddle)
- **Mail (Apple Mail)** — every account Mail has, no sign-in
- **Collect invoices** — Settings › Apps › Mail: the e-invoices (XML) of the last N days become rows of the sheet "Invoices" in your Excel book — seller, tax codes, series, number,…
- **Notes (Apple Notes)** — **Word** (each run's report as a .docx in Documents › KOY Agents › Reports) and **Weather** (MET Norway forecast for your place) apps
- **Excel tables** — besides the run log, agents can add rows to a sheet of their own, keyed so nothing is added twice
- **Chat with KOY on Telegram and Zalo** — /status, /agents, /run <agent>, /help — anything else goes to your Assistant and its answer comes back (Settings › Apps › "Chat with KOY here"; only your…
- **Run when a file arrives** — KOY Pro: pick "When a file arrives" for an agent or a workflow and the folder to watch (Documents › Inbox, ~/Downloads or a full path)
- **Screen time** — with your OK, KOY notes which app is in front (names only) so the Assistant can suggest breaks
- **Privacy** — personal details (emails, phone numbers, card and account numbers, codes) are masked before any model reads them; Sensitive sources (senders and apps) are…
- Each app's card has **How it works**, and Afliz can switch an app off for everyone (the card says so)
- **Mail, Calendar and Notes on Windows** — Settings › Apps: Mail and Calendar work with classic Outlook (in Microsoft 365 or Office) — every account's Inbox and calendar, no sign-in — and Notes with…
- **19 languages** — Settings › General › Language: English, Tiếng Việt, 日本語, 한국어, 简体中文, ไทย, Bahasa Indonesia, Bahasa Melayu, Français, Deutsch, Español, Português, Italiano,…
- **Move to tab** — an agent's card (More settings › Tab) or a workflow's panel moves it to another tab
- **Open at login** — Settings › General: KOY Agents opens when you log in to the computer, so scheduled agents and alerts start without opening it by hand
- **Skills** — an agent can have a built-in skill KOY runs before its model
- **Invoice totals** — in Excel: after every scan, the sheet "Invoice totals" adds up all the invoices collected so far — by month and by seller (number of invoices, before tax,…
- **Amounts worked out and checked** — when an e-invoice leaves out its total, VAT or amount before tax, KOY works it out from the other two, the VAT rate or the invoice's lines

### Changed

- **App icons** — Settings › Apps and the map: on a Mac, Mail, Calendar, Notes, Weather, Excel, Word, Zalo and Telegram show their real icon when the app is installed — macOS…
- The Weather card always credits its data: "Weather data from MET Norway (CC BY 4.0) · place search © OpenStreetMap contributors"
- **No more beta plan** — signed-in testers' "Beta (unlimited)" ends — your licence decides Free, trial or Pro
- The map fits in agents added from outside the app, and Fit to screen always fits
- **"Share usage events"** — the question when KOY Agents first opens and the switch in Settings › Permissions now say exactly what is shared — usage events (the app opening, agents and…
- **The Assistant does it when you say OK** — in KOY, on Telegram and on Zalo: instead of telling you what to type, it says what it will do — e.g. make an agent that moves GitHub mail to Junk, then run…
- **"update <agent>: …"** — in the chat (KOY, Telegram, Zalo) adds to that agent's skill — e.g. *update Inbox Watch: move GitHub notifications to Junk* — the same as saying it in the…

### Fixed

- **Zalo** — connecting the bot never found your chat, because Zalo only hands over a message that arrives while KOY is listening
- Mail: Connect no longer fails when the inbox's first message has moved

## [0.5.0] - 2026-10-14

### Added

- **Language setting** — Settings › General › Language: Automatic follows your Mac's languages and region, or pick one
- **Calendar (macOS)** — connect your Mac's own Calendar in Settings › Apps — every calendar the Calendar app shows (iCloud, Google, Exchange…)

### Added

- **Your Assistant on the desktop** — the KOY Agents logo floats on top of your other apps (with a badge for reminders); drag it anywhere, click it to open today's reminders, your next events…
- **Drag files onto the chat** — or pick them with the paperclip
- **Google Drive, Docs, Sheets and Slides** — in Settings › Apps — one Google sign-in for all four, read-only
- **Search in Settings › Apps** — find an app by name or what it does; once Google Drive is connected, the same box finds your Drive files, with *Copy link* to paste one into a skill
- **Share usage data (optional)** — KOY Agents asks once whether to share usage data — the app opening, agents and workflows being created (with the template's name) and runs

### Changed

- **Signing in, upgrading and connecting happen on afliz.com** — (afliz.com/account/) instead of the earlier address, which is now only for development builds
- **One KOY Pro for KOY Agents and KOY IDE 2** — Pro is the same $10-a-month KOY Pro subscription as KOY IDE 2's, so paying once unlocks both apps
- **Messages appear on the map's toolbar** — on the same line as ＋ New, instead of over the top of the map (above a dialog while one is open)

## [0.4.0] - 2026-10-13

### Added

- **Agents run on OpenAI, Google Gemini and Ollama** — not only Claude: the keys in Settings › AI providers now work
- **Alert agents** — an agent whose result starts with P1, P2 or Quiet (card › More settings › Alert agent)
- **Workflow steps work from the steps before them** — in a workflow run, each agent gets the results the earlier steps sent on (what you approved, or your edited version), so the last step can bring them all…
- **The Browser reads news feeds and public data** — an RSS or Atom feed named in a skill becomes a list of dated headlines with their links and a short summary, and data from a public API (JSON, CSV) is read…
- **Schedules at clock times run** — *Every morning at 8:00*, *Weekdays at 8:00*, *Every Monday at 9:00*, *Every evening at 18:00* and the new *Twice a day at 8:00 and 20:00* now start the…
- **Departments** — a tab with its agents and workflows, written down in `departments/*.json` and built by KOY IDE 2's pipelines
- SDK: `tabs()`, `tab()`, `createTab()`, `switchTab()`, `updateTab()` (name, description, colour), `updateWorkflow()`, and `updateAgent()` takes `apps`,…

### Changed

- **On a Mac, the top bar is the title bar** — The window buttons sit in it and you move the window by dragging it (anywhere outside its buttons and the search box; a double click zooms), instead of by a…

### Removed

- **Apps KOY didn't really connect to** — Gmail, Slack, Notion, Calendar, Google Drive, WhatsApp, Zalo, Facebook, Instagram, Threads and Files were placeholders — *Connect* only flipped a switch,…

### Fixed

- **The Apple silicon (arm64) Mac app opens again** — Without a Developer ID it shipped with only the compiler's signature, which macOS rejects on Apple silicon as "damaged", so the Intel build was the one that…

## [0.3.0] - 2026-10-13

### Added

- **Sign in, and KOY Agents Pro** — sign in with the same KOY account as KOY IDE 2 (Google, GitHub or a link by email, on KOY's account page in your browser)
- **`koy-ops`: the loop with KOY IDE 2, from the command line** — `koy-ops handoff` turns each result you passed from your build-source agents (Feedback Triage and Site Watch unless you name others) into one KOY IDE 2…
- **`koy-agents log`** — recent activity — runs, reviews, approvals — newest first (`--agent`, `--limit`, `--json`)

### Changed

- **Two plans, Free and Pro** — the Team plan is gone from Billing & plan; "run when a file arrives" needs KOY Agents Pro

### Fixed

- **KOY Agents for Windows updates itself** — like the Mac app: it checks 15 seconds after launch and every 4 hours, downloads a new version in the background and offers **Restart now** or **Later**…

## [0.2.0] - 2026-10-13

### Added

- **Your Assistant answers on your Claude plan while Claude Code is ready** — what its built-in commands don't understand (questions, drafts, advice) is answered by Claude through Claude Code instead of “I'm not sure what to do with…
- **MCP servers** — Settings › MCP servers: give agents extra tools from any Model Context Protocol server — one KOY starts on this computer (a command such as `npx …`) or an…
- **Use your Claude plan through Claude Code** — Settings › AI providers: agents can run on Claude Pro, Max, Team or Enterprise through the `claude` app, with no API key — pick a `claude-code:` model

## [0.1.0] - 2026-10-12

### Added

- **KOY Agents for macOS, Windows and Linux** — build your own agents, workflows and automations on one map — tabs, cards, workflow frames, schedules and apps, with plan limits for guests and signed-in users
- **Runs you approve** — an agent's result waits in the sandbox until you review it; your reviews teach it learned preferences and named checks, and the trust ladder lets it do more…
- **Real runs** — agents read the web pages their skill names with the read-only Browser app (GET only: pages, sitemaps, robots.txt and link checks) and write their result…
- **Your Assistant** — reminders, a daily plan, culture tips and a screen-time view in the dock, and a chat that answers in plain words and takes requirements for each agent
- **The `koy-agents` command line and the SDK** — `@koy/agents-sdk`: run agents, review their results, teach preferences, run workflows and talk to the Assistant from a terminal or from code, through the…
- **Automatic updates** — the app checks for a new version shortly after launch and every 4 hours, downloads it in the background and offers **Restart now** or **Later** (it installs…

[2.0.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v2.0.0
[1.7.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.7.0
[1.6.4]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.6.4
[1.6.3]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.6.3
[1.6.2]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.6.2
[1.6.1]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.6.1
[1.6.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.6.0
[1.5.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.5.0
[1.4.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.4.0
[1.3.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.3.0
[1.2.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.2.0
[1.1.1]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.1.1
[1.1.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.1.0
[1.0.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v1.0.0
[0.5.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v0.5.0
[0.4.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v0.4.0
[0.3.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v0.3.0
[0.2.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v0.2.0
[0.1.0]: https://github.com/https-afliz-com/afliz-koy-agents-release/releases/tag/v0.1.0
