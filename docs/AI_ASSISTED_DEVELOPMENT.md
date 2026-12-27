# AI-Assisted Development — Human-Directed System Design

The project owner directed the product concept, system architecture, process boundaries, browser integration, feature requirements, data flows, privacy expectations and iterative remediation. AI coding tools generated the source code under that direction.

This is **human-directed system design with AI-assisted implementation**. It is not a claim that the project owner manually authored every line of Rust, TypeScript, JavaScript or PowerShell.

## Engineering work represented

- Decomposing network intelligence into Core, dashboard, browser companion, Native Messaging host, IPC, persistence and Windows platform layers.
- Designing process lifetimes, restart supervision, bounded IPC and a closed command protocol.
- Defining browser-to-Core event batching, acknowledgement and deduplication flows.
- Separating measured, estimated, unknown and deliberately unavailable telemetry.
- Designing privacy boundaries around hostnames/counters rather than full URLs or page content.
- Defining DNS tools and explicit limits rather than claiming an unimplemented transparent proxy.
- Iteratively hardening source paths and documenting features that remain disabled until their telemetry schemas can be validated.

AI coding tools generated the implementation. The project owner directed requirements and architecture, reviewed/refined generated behaviour and drove remediation. Runtime and performance claims remain limited to the evidence in ChanduNet/docs/REMEDIATION_STATUS.md.

## Portfolio headline

**Human-Designed Systems Architecture · AI-Assisted Rust, Browser and Desktop Implementation**

A multi-process Windows network-intelligence system designed around native telemetry, browser integration, IPC, persistence and a desktop control surface.
