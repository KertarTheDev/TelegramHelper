# Helper

## What Helper does

| Surface | Pilot behavior |
| --- | --- |
| Owner's private assistant | Research questions, identify or describe what is pictured in a photo, and turn voice messages into transcripts and text notes. Use live search and clickable citations when current evidence is needed. Send all answers and reminders in the owner’s bot DM. |
| Private reminders | Schedule clear future reminders from text or voice. Measure elapsed durations from the Telegram message timestamp without asking for a time zone. Send a receipt with the action, date, time, zone, and Cancel button. Ask for missing or ambiguous details. |

## Decisions

| Decision | Status |
| --- | --- |
| Owner-only research, photo identification, voice transcription and notes, and automatically scheduled reminders delivered in the bot DM | Confirmed |
| Owner-only image generation and editing initiated with `/image` or `/edit`, with a private budget receipt | Confirmed |
| Only the owner’s bot DM accepts requests | Confirmed |
| Telegram shortcuts | Offer the same ten icon-labeled shortcuts through the native Telegram command menu in the owner DM and the persistent reply keyboard alongside ordinary text and voice requests. Keep reminder cancellation and topic links inline. Scope a selected mode to a direct reply in the same topic. Offer transcription without acting on the spoken request. |
| Deployment | Docker Compose on an always-on Linux host |
| Spending | Confirmed US$100 monthly total with US$50 allocated to Helper and a US$10 cap per request. All three limits are configurable. |
| Renewal date | Operator setting, defaults to the first day of each month at midnight UTC. Explicit fixed grants remain supported. |
| Model selection | Use the strongest available model for research and answers with at least medium reasoning. Use high effort for complex research planning and review by default. Use Luna at low effort for routing, reminders and notes. Image generation and editing use Sunburst at high quality. |
| Prompt caching | Keep chronological topic histories and independent research journals eligible for reuse. Default to 30 minutes with an optional 12-hour lifetime. Report reused tokens and net savings after write costs in `/status`. |
| Research limits | The owner requested cost-based research with progress updates. Apply the configured spending caps across the whole request. Do not impose a job deadline, turn count or source count. |
| Image follow-ups | Keep the relevant subject and corrections when the owner discards an edit and asks for a fresh image in the same topic. |
| Private conversation | Confirmed token-based history at the advertised model window, subject to input, retention and spending limits. Include transcripts, photo context, generated image briefs and confirmed replies. Split long replies and preview validated citations. |

## Pilot controls

- Authorize the owner by numeric Telegram user and chat IDs. Ignore other senders and destinations. Recheck the destination before delivery.
- Keep topic memory for seven days, research events for one day and minimal delivery records for 30 days. Never send raw conversation history to web tools.
- Maintain one poller, durable update deduplication, delivery reconciliation and spending reservations before paid calls.

## Pilot acceptance

1. A direct question from the owner gets a private response. An unauthorized DM or an update from an unrelated chat triggers no paid work.
2. The owner's photo gets a private description or identification with uncertainty where appropriate. A voice message gets a transcript and can produce a clean note. A clear reminder is scheduled immediately and still delivers after a process restart. Forwarded audio produces a transcript and the bot deletes the forwarded copy only after confirmed delivery. Unauthorized requests trigger no media downloads or paid media calls.

## Research and topic continuity

One general-purpose research flow handles stock quotes, travel, product comparisons and other questions requiring external evidence. Simple requests use direct search. For complex requests the lead assigns independent questions to specialists with separate contexts and a shared spending limit. Each specialist can perform multiple searches and return cited findings, alternatives, reasons for rejection, confidence and gaps. The lead can reopen an investigation, verify claims and compare the results before an independent review. Deliver the cited answer to the original topic.

Support ordinary questions, explicit `/research` requests and the topic button. Resolve same-topic follow-ups before search. Ask for missing essentials before starting paid web work. For complex questions, plan independent investigations and check the result against the original constraints. Review claims against cited evidence, distinguish estimates from confirmed details, and label partial results. Travel research should check exact dates, transfers and total party costs. Live availability can remain unknown.

Topic buttons and typed or spoken intent support research, drawing, editing, and reminders. An uncaptioned photo is available for a follow-up within the configured token window and seven-day expiry. Direct voice requests use the same reply formats as typed requests. Offer a short spoken version only when audio is requested or needed for the task, such as demonstrating pronunciation. Direct voice messages and forwarded recordings are deleted from the bot chat only after confirmed transcript delivery. Forwarded recordings do not issue commands.
