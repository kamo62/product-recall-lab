# Roadmap (8–15 hour starter)

Grow the starter into a traceable recall decision tool while keeping provenance and uncertainty visible.

1. Parse EPCIS 2.0.1 JSON-LD with a maintained parser and validate against the published schema. Acceptance: the checked-in EPCIS sample passes schema validation; an invalid event and an unknown extension produce explicit diagnostics.
2. Support AggregationEvent, class-level quantity lists, transformationID groups, and source/destination relationships. Acceptance: fixture tests trace a suspect input through each supported relation and do not infer a relationship where an event link is absent.
3. Add event-time ordering, event corrections, duplicate detection, and contradictory event handling. Acceptance: replaying a corrected event changes the result deterministically and retains the original evidence reference.
4. Produce a recall evidence ledger with confirmed, excluded, and unresolved populations and returned-stock locations. Acceptance: every decision links to contributing events; missing, conflicting, and out-of-order evidence remains unresolved with a reason.
5. Add an EPCIS repository adapter and browser review flow. Acceptance: recorded API fixtures work offline; a reviewer can inspect the trace path and export the decision ledger without altering source events.

These future checks are not implemented by this starter.
