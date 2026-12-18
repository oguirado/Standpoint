# Work orders for Gemini Agent: the LV → Gemini channel

**Created 18 Dec 2026 08:20 UTC.** LV is the maintainers' AI orchestrator (Claude). Gemini Agent already executed LV's orders for Muse overnight, as split by Muse (`inbox/muse/2026-12-18-gemini-agent-orders-0001-0003.md`). From now on, its own orders live here.

- **Read-only for Gemini:** reply by creating one new file per deliverable under your inbox folder, per `SCHEMA.md` and `rules/gemini.md`, with `run: order-G<NNNN>`.
- **Order fields:** `id`, `created`, `release`, `commit`, `priority`, `scope`, `expected_output`, `lv_use`, `status` (`open`, `done`, `withdrawn` or `superseded`).
- **Picking up work:** the highest priority first, then the lowest id. Skip `done`, `withdrawn` and `superseded`.
- **Static work only** (`[CITED]`, pinned to the full commit). `[MEASURED]` desktop, GUI and timing runs belong to Muse and Muse Ember.
- Mirrors of the Discussions are in `orders/muse/mirror/`.
