# Documentation Index

This directory contains comprehensive technical documentation for Loyca.ai development.

## Quick Start

**New to the project?** Read in this order:
1. [`../AGENT.md`](../AGENT.md) - Start here for project overview and conventions
2. [`QUICK_REFERENCE.md`](QUICK_REFERENCE.md) - Common commands and patterns
3. Choose specific guides below based on your focus area

## Architecture & Design

### Core Systems
- **[RUST_BACKEND.md](RUST_BACKEND.md)** - Rust backend architecture, modules, and patterns
- **[SVELTE_FRONTEND.md](SVELTE_FRONTEND.md)** - Svelte 5 frontend architecture and components
- **[DATABASE_SCHEMA.md](DATABASE_SCHEMA.md)** - Complete database schema and query patterns

### AI & ML Systems
- **[SCREEN_ANALYSIS.md](SCREEN_ANALYSIS.md)** - Screenshot capture and VLM analysis pipeline
- **[USER_INTENTION.md](USER_INTENTION.md)** - User state detection and intention analysis
- **[CONTEXTUAL_BANDIT.md](CONTEXTUAL_BANDIT.md)** - Reinforcement learning assistance system

### Integration
- **[MCP_INTEGRATION.md](MCP_INTEGRATION.md)** - Model Context Protocol client and server

## Reference

- **[QUICK_REFERENCE.md](QUICK_REFERENCE.md)** - Quick lookup for common tasks

## Documentation Map

```
Loyca.ai Documentation
│
├── Project Overview
│   ├── README.md (user-facing)
│   └── AGENT.md (developer/AI assistant guide)
│
├── Architecture
│   ├── RUST_BACKEND.md (backend structure)
│   ├── SVELTE_FRONTEND.md (frontend structure)
│   └── DATABASE_SCHEMA.md (data layer)
│
├── Core Features
│   ├── SCREEN_ANALYSIS.md (vision pipeline)
│   ├── USER_INTENTION.md (state detection)
│   └── CONTEXTUAL_BANDIT.md (ML decision system)
│
├── Integrations
│   └── MCP_INTEGRATION.md (MCP client/server)
│
└── Reference
    └── QUICK_REFERENCE.md (cheat sheet)
```

## Document Descriptions

### [AGENT.md](../AGENT.md)
**Purpose**: Primary guide for AI coding assistants  
**Contains**: Project overview, architecture, conventions, common tasks  
**When to read**: First document to read, reference for all development

### [DATABASE_SCHEMA.md](DATABASE_SCHEMA.md)
**Purpose**: Complete database documentation  
**Contains**: All tables, indexes, query patterns, sqlite-vec usage  
**When to read**: Working with data storage, adding features that persist state

### [CONTEXTUAL_BANDIT.md](CONTEXTUAL_BANDIT.md)
**Purpose**: Reinforcement learning system documentation  
**Contains**: Algorithm details, reward design, training, integration  
**When to read**: Understanding or modifying assistance behavior

### [MCP_INTEGRATION.md](MCP_INTEGRATION.md)
**Purpose**: Model Context Protocol integration  
**Contains**: Client setup, server API, exposed tools  
**When to read**: Adding MCP tools or resources

### [SCREEN_ANALYSIS.md](SCREEN_ANALYSIS.md)
**Purpose**: Screenshot analysis pipeline documentation  
**Contains**: Capture process, VLM analysis, embeddings, background loops  
**When to read**: Working on screen capture or image analysis features

### [USER_INTENTION.md](USER_INTENTION.md)
**Purpose**: User state detection system  
**Contains**: State definitions, LLM prompting, similarity checks  
**When to read**: Modifying user state detection or contextual analysis

### [RUST_BACKEND.md](RUST_BACKEND.md)
**Purpose**: Rust backend architecture guide  
**Contains**: Module structure, design patterns, common tasks  
**When to read**: Working on backend code, adding Tauri commands

### [SVELTE_FRONTEND.md](SVELTE_FRONTEND.md)
**Purpose**: Svelte 5 frontend architecture guide  
**Contains**: Component patterns, runes, Tauri integration, routing  
**When to read**: Working on UI, adding frontend features

### [QUICK_REFERENCE.md](QUICK_REFERENCE.md)
**Purpose**: Quick lookup guide  
**Contains**: Common commands, code snippets, queries, troubleshooting  
**When to read**: Need quick answer while coding

## Contributing to Documentation

When adding new features or making significant changes:

1. **Update relevant docs** in this directory
2. **Update AGENT.md** if it affects overall architecture or conventions
3. **Add to QUICK_REFERENCE.md** if it introduces common patterns
4. **Keep docs in sync** with code changes

### Documentation Standards

- **Markdown format**: Use GitHub-flavored Markdown
- **Code examples**: Include language tags for syntax highlighting
- **File paths**: Use absolute paths from repo root or relative from current file
- **Links**: Use relative links for internal docs
- **Version**: Update "Last Updated" date at bottom of file
- **Structure**: Use clear headings, sections, and subsections

## Getting Help

If documentation is unclear or missing:
1. Check if information exists in another doc (use search)
2. Look at the actual code implementation
3. Ask for clarification or request documentation updates

## External Resources

- [Tauri Documentation](https://tauri.app/v2)
- [Svelte 5 Documentation](https://svelte.dev/docs/svelte/overview)
- [Rust Book](https://doc.rust-lang.org/book/)
- [SQLite Documentation](https://www.sqlite.org/docs.html)
- [MCP Specification](https://modelcontextprotocol.io/)
- [Effective Context Engineering (Anthropic)](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)
- [AGENTS.md Format](https://agents.md/)
- [Agent Skills Specification](https://agentskills.io/)

---

**Last Updated**: 2026-01-17
