# AI Usage

## Overview
This document describes how AI was used in this project and the reasoning behind it.
The reason this exists is because people rightfully have reservations about
using a project with AI usage in it; primarily due to security, privacy, and performance concerns.
So, this document was written to describe how AI is used in this project to give any users/readers information about
whether or not they want to use this project or not. Additionally, this document is 
without any AI assistance to try to convey the point that the quality of the project is
important and isn't just vibe-coded to get a quick and dirty solution to a problem "fixed".


## Decisions
This section is about how certain decisions were made and which ones were made either: with no AI at all, partially AI guided, or completely done by AI.

### No AI at all
- Deciding Rust as the server language
- Deciding TypeScript as the frontend langauge on the web client
- Hosting decisions (allow/use reverse proxy, using TLS, etc.)
- Organization of project/code
- CLI/GUI model split and interaction between dependency independence
  - API doesn't know about GUI/CLI
  - Types don't know about API
  - Separation of actions for better code management
- REST routing endpoints
- File validation and limits (trying to keep configuration user dependent, not random limits arbitrarily decided)
- Server implementation details:
  - Deciding that rooms for example are no different from the concept of a "DM", since DMs are just hidden 2-party rooms
  - That rooms have types (Public or Private/Hidden)
  - Game activity reporting on different platforms
  - Flat server layout with rooms that determine membership interactions, rather than a Discord-like "Guild" + Channel split
  - Room scoped calls instead of server-wide call
  - Per room user permissions
  - Etc.
- Listener System
  - Wanted UI to be detached from logic since a user's details should have no hard dependency on the UI and vice-versa

### Partially guided by AI
- "bugs" reported by AI, and making a list for human review
  - Lists were reviewed on whether or not to fix or skip items reported
- SQL files (their data-type structure) and human review of:
  - Names
  - Real use case testing (what tables can be split or removed outright)
- Comment/Docstring details (human review and/or edited)
- What frontend library to use:
  - Was set on TypeScript for scripting but not sure what library to use for the layout and presentation
  - AI found Svelete/Vite and after reviewing found it suitable
- Database Type:
  - Set on simple and SQL but unsure if PostGres or SQLite was the better choice
  - After back/forth found that despite PostGres having more verbose types that it was more setup needed than SQLite for end users

### Completely made by AI
- Which crates to use in the server (human oversight):
  - Hard rule that no new dependencies should be added unless strictly necessary for a feature
  - Re-implementing something from scratch would be easier to maintain if it is smaller than pulling in a crate with tons of non-needed code
  - Checked for overlapping packages to reduce depdencencies
  - Setup `--features` flag so users can remove packages/services they do not need from build
- WebRTC implementation (completely vibe-coded):
  - Will eventually revisit (or outright remove), this was all done with little review since there was demand for a quick way to get video/screenshare calls working
- Server socket implementation:
  - Not too familiar with web sockets so there was some research while reviewing, but mostly followed the recommended code edits for message/activity reporting
- Xbox/Push services (human oversight):
  - AI found endpoints (for xbox) and was useful in project for it to determine how to get Xbox profile status (it did also suggest websocket for this)
  - Told it to provide URLs as documentation and where it found relevant endpoints for user review
  - Push service is still mostly a blackbox but a must for mobile users, so it was allowed to be AI driven (also told it to provide spec and URL in comments)

### How decisions are made and code reviewed

#### Dealing with over-enthusiatic edits
AI tends to produce code that compiles and "fixes the problem" in a given prompt, but
duplicates logic, doesn't scale, or relies on tricks to get it working. Code in this project
is meant to be short, concise, and (mostly... hopefully) reusable. Generated code that
doesn't meet this standard is either regenerated with a new prompt or reorganized by hand.

For example, the generated web client code displayed a user's display name in a room
member column by passing members in the member componenent, passing a member object into
each row, and copying the value. A name change (or any other change) would then need direct
access to the member column, the row, the identity tab, **and** everywhere else the user's
details appear. That would have created multiple layers of dependencies, making it almost
imposssible to change or add user details without changing everything they touch. Developer review caught it, and a subscriber/listener system was written before the agent went off
continuing that direction. Having a "human in the loop" helped prevent code bloat and
agents going off on their own. 

Edits that patch a single bug or "issue" in isolation are treated with suspicion. Fixing
misbehaving code shouldn't take changes to 10 files and 100 lines, unless the design itself
was faulty. Most of those suggestions are rejected, followed by a new prompt or session, or
manually fixed.

#### Scoping changes
In terms of bug finding occasionally agents are used to find any in the repo.
From the results reviewed about 50-60% of the reported "bugs" are nonsense or pedantic
(called an error but isn't) and are ignored. The rest are manually reviewed to see if there
is an actual bug or unexpected behavior, however asking "for" bugs will always generate a
response from an agent of it "finding" bugs. So reported bugs tend to be skeptically
reviewed, though it does occasionally find some, so it is somewhat useful.

When it comes to decision making (ie. new featues or code) broad ideas with no code
generation are used at first to brainstorm broad ideas that can be narrowed down.
Then used to get more specific, dervive a plan, then have an agent generate a document on
the plan. The document is then reviewed several times and edited it if anything incorrect
is found, then a new session is created for an agent to implement the details. The size of
these features varies, but are erred on the side of smaller changes because it leaves more
chance for a reviewer to stop and fix or change anything. A line by line edit is preferred
instead of invisible `sed` edits since it allows someone to visually look at diffs before
any real code change occurs. This has helped out so many times since it lets someone stop
an agent before it starts going in a completely wrong direction.

AI Usage goes as follows:
- Known bug fixing and simple feature implementation (entirely manual)
- Medium feature implementation (human derived plan, AI review, AI plan, human review, AI code generation, human review, 2 previous steps until done)
- Large feature implementation (two paths)
  - Break into smaller pieces (make into medium feature implemenation)
  - Entirely AI generate and manual test feature to see if it is desired, then revert code changes and write plan on feature

## Final Notes
AI agents sped up getting the project to a deployable state. Some features are AI coded or
assisted so they reach a usable state sooner. Meaning worse code is accepted to make it
available, this is generally not accepted by repo maintainer(s) and as time goes on more
and more of this project will lean less on it. More reviews, more changes, etc; to ensure
that this project isn't just vibecoded nonsense.

## Agents Used
- Claude (Opus 5, Sonnet 5.5, Opus 5.5)
- Qwen (3.6 27B, 3.6 35B-A3B, 3.8 27B)
