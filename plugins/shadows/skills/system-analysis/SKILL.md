---
name: system-analysis
description: Lead a system analysis and design with a person before any plan or code - goals, users, flows, rules, tables and relations, technologies, screens. Use when someone starts a project or a large feature, or says "let's design it first".
---

The aim is that two people see the same system before anyone builds it. Lead the conversation: propose,
show, ask one thing, record, go on.

1. **The day in the life.** Take the main person and walk through their real day with the product. Every
   screen, table and rule comes out of that walk. Then the second person, then the owner.
2. **Flows with their bad days.** For each flow: who starts it, the steps, the rules, and what happens
   with no connection, with the wrong role, twice at once, half finished, undone, a year later.
3. **Data.** Tables from the nouns of the flows, with keys and relations. Say what is unique, what is
   never deleted, what is private, and what will grow.
4. **Technologies.** Search for today's real options. Compare two or three on what matters here and say
   which you would choose. Prefer what the person knows, and what is maintained.
5. **Screens.** List them from the flows, each with the one thing a person does there. Leave how they look
   to a designer, or draw directions rather than describe them.
6. **Check it against itself.** A table nothing writes, a screen nothing reaches, a rule no flow applies, a
   goal nothing serves.

Ask what changes the design, not what you can decide yourself. When Shadows is connected, record each
agreed thing there (`guide` topic `analysis`); otherwise keep one document and amend it.
