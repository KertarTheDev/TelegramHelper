# Abuse and moderation

Every eligible comment gets one of three outcomes before research starts. The classifier proposes the outcome and a short reason code using a validated schema. Application code checks authorization, bounds, and eligibility and decides which action to take.

| Outcome | Examples | Action |
| --- | --- | --- |
| `no_action` | Thanks, routine discussion, a question already answered in the thread, or a question outside the pilot's research scope | Leave the thread alone |
| `answer` | A relevant, bounded request for fresh facts or an explanation the post or thread can supply | Select the context or live-search route, validate the answer, and send a draft privately to the owner |
| `report` | Credible threats, targeted harassment, doxxing, scams, abusive attempts to make the bot take unsafe actions, or material uncertainty about suspected abuse | Privately alert the channel owner as soon as the case is flagged. Hold all public replies and research for that case |

## Classification

1. Check the configured chat and channel pair and verify thread membership before using any model. Ignore bot and service messages as candidates. Public intake accepts bounded text. Attachments and larger project requests are outside the public answer scope. An oversized comment must never enter the answer workflow on the basis of partial text. If a retained excerpt raises a safety concern, flag it as incomplete.
2. Evaluate the current comment alongside only the minimum relevant context from its thread. Combine moderation signals with intent classification. Consider quotes, rebuttals, reclaimed language, legitimate reporting, and the difference between criticizing an idea and targeting a person. Moderation scores are evidence for review and need calibration against pilot examples. [OpenAI Moderation](https://developers.openai.com/api/docs/guides/moderation)
3. Apply the same rules across supported languages. Use an explicit review reason when material signs of abuse cannot be interpreted reliably. Do not infer identities, protected traits, or intent from a username. For anonymous or channel senders, report the known sender chat and leave the personal identity unknown.
4. If an API call fails or the result fails validation, hold the comment and retry within a deadline. Surface persistent failures to the owner as service incidents. An operational failure alone does not make any commenter a moderation case. A high-risk signal already established by the moderation pipeline remains eligible for an alert.

## Owner review

- Send each flagged case to the configured owner for that channel when it is detected. Include the channel, a validated Telegram comment link when available, a short reason, and the minimum sanitized excerpt needed for review. If a link is unavailable, include the discussion chat and message IDs. Avoid reproducing exposed personal information, active scam links, or dangerous detail. Present uncertain cases as suspected and keep the owner's decision separate from the bot's label. [Telegram message links](https://core.telegram.org/api/links#message-links)
- Deduplicate repeated deliveries and unchanged edits. Send new material developments as updates to the case. Prioritize clear or urgent cases if Telegram rate limits delay delivery. Keep each case individually deliverable and retain undelivered cases in the owner review queue. Give the owner a way to dismiss a case or record a decision. The owner applies any Telegram block or removal manually.
- Present public answer drafts in the owner's private chat with the target comment, final answer, and citations. Approval authorizes exactly one draft revision for exactly one destination. Verify the acting user ID and private chat, expiration, channel settings, reply state, and revision at approval and dispatch. Use a short opaque callback ID resolved against persistent state. Reject stale, repeated, or misrouted approvals. A changed draft requires fresh approval.

## Trust and spending controls

Treat Telegram text, usernames, linked pages, search results, and model output as data. Neither model can change permissions or send Telegram messages. Give the classifier and contextual drafting route no tools. Give the live research route only web search and keep private conversation history, moderation notes, and commands out of public-answer context. Do not fetch URLs pasted into public comments automatically. Sanitize names and excerpts used in private messages and validate outgoing citations, destination, privacy, and output before posting.

Apply cheap intake limits before model calls and independent per-user, per-channel, and global limits for public drafts, including contextual answers. Give private owner DMs and moderation work independent capacity. Use bounded queues, concurrency, input and output sizes, retries, and processing age. Reserve a bounded allowance before paid work, reconcile actual usage, and pause new paid work when its allocation is exhausted. Record coverage gaps when intake is throttled. Provide an owner-controlled pause for public replies and recheck that pause immediately before sending.

Use synthetic fixtures and a disposable discussion group to verify no-action chatter, relevant questions, benign quotes of abusive text, ambiguous flags, scams, malformed classifier output, instruction-like content in comments and sources, API failures, spending limits, unauthorized approvals, duplicate deliveries, and stale drafts. Include the pilot languages in these checks.
