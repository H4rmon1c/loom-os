# Loom Assistant provider contract

Protocol version 1 is a provider-to-engine event stream. Providers emit `Started`, bounded `TextDelta`, `ToolRequest`, `Completed`, `Cancelled`, or `Failed`. The trusted engine owns the state machine and rejects unsupported versions, unknown fields, invalid ordering, terminal trailing events, duplicate call identifiers, non-object arguments, nonempty observation arguments, and requests outside the fixed read-only catalog.

A provider requests a capability by stable name; it never executes one. Capabilities accept no model-controlled arguments in this checkpoint. The engine applies event, text, evidence, and tool-call budgets before dispatch. Cancellation, failure, and completion are terminal.

Evidence is distinct from provider prose. It records capability, source, collection time, status, typed facts, bounded raw observation data, and truncation. Observation text is untrusted data and cannot create events or capabilities.

Future adapters, including Hunter's unpublished Colibri adapter, must convert their stream into this contract. They must not expose filesystem access, process execution, root authority, arbitrary tools, or model-selected network destinations.
