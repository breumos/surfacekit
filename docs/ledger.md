# Scico rules ledger

Every rule, preference, constraint and decision the user stated, verbatim, in the order they said it.
Append-only: a changed rule gets a new row, and the old row's status becomes `superseded by U-xx`.
Kinds: business (filed where the project keeps its business rules), working (how we work; coding rules go to .claude/rules/ or .agent/rules/ when
the project uses them), constraint (scope, limits).

| id | said (verbatim) | kind | status | lives in |
|---|---|---|---|---|
| U-01 | "now start making generic framework like cms, auth area, models and these things." | constraint | active | docs/session/state.md |
| U-02 | "then we later start making other things." | constraint | active | docs/session/state.md |
| U-03 | "start making foundation. first tell me what u will build" | working | active | docs/session/state.md |
