# Helper pilot

## What Helper does

| Surface | Pilot behavior |
| --- | --- |
| Owner's private assistant | Research questions, identify or describe what is pictured in a photo, and turn voice messages into transcripts and text notes. Use live search and clickable citations when current evidence is needed. Send all answers and reminders in the owner’s bot DM. Skip the public moderation workflow. |
| Private reminders | Schedule clear future reminders from text or voice. Send a receipt with the action, date, time, zone, and Cancel button. Ask for missing or ambiguous details. |
| Public linked discussion | Watch new comments on a configured public channel. Help make commenting worthwhile with concise answers that fit the channel’s informal tone. A bot mention is optional. Classify intent before doing paid research. |
| Public answers | Draft a short explanation or a gist of a complex question. Cite sources for researched facts and match the language of the comment. Publish a reply to the exact comment only after the owner approves it. Requests to build a large project are outside scope. |
| Moderation | Privately alert the channel owner as soon as each case is flagged, including ambiguous cases with material signs of abuse. The owner investigates and takes any action in Telegram. |

The pilot uses the owner’s bot DM for private requests, answers, and reminders, and one public channel with a linked discussion group for community replies. The owner-only Telegram channel is outside bot intake. Public intake is text-only with bounded thread context. A new comment on an old post remains eligible if the thread can be verified from delivered updates or saved state. Private prompts, media, transcripts, notes, and reminders stay separate from public replies and review cases. With private-chat topics enabled, each request in the main bot DM starts a new topic automatically. Follow-up messages in that topic continue its separate conversation history. The default window uses up to 30 preceding conversation messages per topic for seven days. The owner can check the count and photo availability with `/status`.

## Public answer scope

- Use the question and the post's context to decide whether there is a useful answer that fits a single Telegram message. A short explanation of a term in the post or a summary of a recent release fits. Draft directly from the supplied post or thread when it answers the question, and attribute the explanation to that context. Use current sources for claims that need verification.
- If a request calls for creating a deliverable, sustained research, repeated tool use, or a long implementation, answer a clearly separable in-scope question only when the answer would stand on its own. Otherwise leave the comment alone. A request can be benign and outside the pilot's remit.
- Proposed effort limits are one draft per comment, one bounded evidence-gathering pass per researched draft, and a target of up to about 150 words. Give the gist first. Allow a brief friendly aside when it suits the thread.
- Configure a deployment budget for OpenAI API usage. Proposed public defaults are **three drafts per day across the channel** and **one draft per commenter per day**. Count context-only drafts toward both limits. Track paid classification and drafting against a configurable allocation within the shared grant. Give private work its own allowance and reserve some public capacity for moderation. When the draft allowance is exhausted, continue moderation within its allocation. Deliver already-flagged alerts and notify the owner privately if the moderation allocation is exhausted and coverage pauses.

## Decisions

| Decision | Status |
| --- | --- |
| The owner approves every public draft | Confirmed |
| Any relevant question requiring current sources qualifies for research | Confirmed |
| Alert the owner privately as soon as each flagged case is detected | Confirmed |
| Broad public topics, short answers and explanations, and replies in the commenter’s language | Confirmed |
| Owner-only research, photo identification, voice transcription and notes, and automatically scheduled reminders delivered in the bot DM | Confirmed |
| Owner-only image generation and editing initiated with `/image` or `/edit`, with a private budget receipt | Confirmed |
| Private requests also come through the bot DM | Confirmed |
| Short public explanations grounded in the post or thread can skip web search | Confirmed |
| Deployment | Docker Compose on an always-on Linux host |
| Pilot grant allocation | Confirmed US$100 monthly total and US$50 private allocation. Configurable defaults for the other US$50 are US$35 for public drafting and research and US$15 for classification. Three drafts per day and one per commenter. |
| Renewal date | Operator setting, defaults to the first day of each month at midnight UTC. Explicit fixed grants remain supported. |
| Private conversation | Confirmed at least 25 previous messages by default, including voice transcripts and photo context. Split long replies and preview validated citations. |

The starting design uses OpenAI's hosted web search, Rust 2024, SQLite, and Telegram long polling. Keep public monitoring off until the public channel and usage limits are configured. Keep all writes limited to the authorized owner and approved destinations. For private photos, distinguish what is visible from a tentative identification. For voice, make the transcript and any generated note distinguishable and flag uncertain details before scheduling an action.

## Pilot controls

- Configure the owner's numeric user and private chat IDs, permitted channel and discussion pairs, per-channel scope and languages, and model and spend limits outside source control.
- Make public replies independently pausable. Keep a private review queue for pending drafts, flagged cases, and delivery failures. Drafts expire after a configurable interval and must be re-researched if the evidence has gone stale.
- Before pilot launch, set the expiry and local retention schedule. Suggested defaults are 24 hours for a public draft, seven days for retained text and drafts, and 30 days for minimal action records. Retain active thread bindings and deduplication keys long enough for the supported comment window. Recheck applicable provider retention and explain the processing to the pilot community before activating group monitoring. [OpenAI data controls](https://developers.openai.com/api/docs/guides/your-data)
- Track eligible questions, draft approval or rejection, owner corrections, false moderation flags, end-to-end delay, throttling, and API usage. Review these with the owner before expanding to other channels.

## Pilot acceptance

1. A direct question from the owner gets a private response. An unauthorized DM or an update from an unrelated chat triggers no paid work.
2. Ordinary discussion receives no reply. A suitable question with no bot mention produces a private draft. A post-grounded explanation skips web search, and a researched answer has clickable citations. Approval publishes exactly one reply to the right comment. Rejection or expiration leaves the thread alone.
3. A flagged comment produces an individual private alert with evidence for owner review. Helper runs without the Telegram permissions for banning members or deleting their messages.
4. An edit, restart, duplicate update, failed classifier, uncertain send, expired draft, or exhausted budget leaves no path to an unintended public reply.
5. The owner's photo gets a private description or identification with uncertainty where appropriate. A voice message gets a transcript and can produce a clean note. A clear reminder is scheduled immediately and still delivers after a process restart. Forwarded audio produces a transcript and the bot deletes the forwarded copy only after confirmed delivery. Public media and unauthorized requests trigger no media downloads or paid media calls.
6. A real test channel confirms top-level and nested comment routing, link visibility for the owner, Telegram rate-limit handling, OpenAI connectivity, and process restart on the deployment host.

## Private assistant upgrade

Helper uses a general-purpose RustE worker for questions requiring external evidence. It searches with OpenAI, inspects sources, follows up on evidence gaps, and delivers its cited answer to the original topic. Stock quotes, flights, shopping, and unrelated current questions use the same worker. The default cap is US$10 per private request and US$0.50 per public comment, inside the existing period budgets. Public drafts still require authenticated owner approval.

Topic buttons and typed or spoken intent support research, drawing, editing, and reminders. An uncaptioned photo is available for a follow-up within the configured last-message window and seven-day expiry. Direct voice requests use the same reply formats as typed requests. Offer a short spoken version only when audio is requested or needed for the task, such as demonstrating pronunciation. Direct voice messages and forwarded recordings are deleted from the bot chat only after confirmed transcript delivery. Forwarded recordings do not issue commands.
