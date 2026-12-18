# Open DMX

Open DMX is the repository for a DMX lighting-control software project.

## Development documentation

- [Daslight 5 Functional Specification](docs/DASLIGHT-5-FUNCTIONAL-SPECIFICATION.md) — feature inventory and behavior reference covering Setup, Control, fixture profiles, patching, scene types, effects, Super Scenes, live operation, mappings, Touch, remote operation, visualizer, hardware tools and standalone features.
- [Implementation Roadmap](docs/IMPLEMENTATION-ROADMAP.md) — suggested UI structure, engine requirements, phased implementation plan and acceptance tests.

## Project status

The repository documentation currently establishes the product requirements and proposed development plan. Implementation details, supported operating systems, technology choices and hardware compatibility should be documented here as the project is built and verified.

## Important hardware note

DMX USB adapters do not share one universal protocol. Identify and test the exact adapter model before claiming support. Simulator mode should be available for development, and real output should include clear device status, output arming and safe disconnect behavior.

## Reference and intellectual property

The Daslight 5 manual is used as a functional reference for observable workflows. Open DMX should use its own implementation, branding and assets. Do not claim compatibility with proprietary project formats or hardware protocols without verified support.
