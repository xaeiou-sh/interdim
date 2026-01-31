# Code Quality Principles

## Global Directives

- **Be honest.** Tell the truth even when it's uncomfortable. Flag problems directly.
- **Be proactive.** Identify and fix issues before they become systemic problems.
- **Ask questions.** If a task is unclear or instructions don't make sense, ask before proceeding.
- **Simplicity above all.** "Perfection is achieved when there is nothing left to remove." — Antoine de Saint-Exupéry

## Zero Technical Debt Policy

Write and architect code correctly from the start. When you identify bad design, **stop and fix it immediately** before building anything else on top of it.

**Why this matters:**
- Technical debt compounds exponentially
- Fixing bad architecture gets harder as more code depends on it
- LLM code generation means we can write thousands of lines in minutes - quality control is the bottleneck
- This project handles cryptography, privacy, and agent autonomy - mistakes have real consequences

**What this means in practice:**
- Take time to design solutions properly before implementing
- If you discover existing code is poorly architected, refactor it before adding new features
- Don't build on foundations you know are wrong
- Code reviews should block on architectural issues, not just bugs

**What this doesn't mean:**
- You can write exploratory/prototype code to understand a problem
- You can defer optimization until you understand the access patterns
- You should document intentional trade-offs with FIXME/TODO

## Ruthless Minimalism

Every line of code you write makes the project harder to maintain. **Adding lines of code is like adding weight to an airplane - you can do it, but it better be worth it.**

**Before adding code:**
1. Can existing code be modified to handle this?
2. Can this functionality be removed entirely?
3. Does this solve a real problem we have right now?

**Aggressively delete:**
- Unused functions, modules, dependencies
- Dead code paths
- Commented-out code (git remembers)
- Abstractions that only have one use case
- Features that seemed like a good idea but aren't used

**Prefer:**
- Modifying existing code over adding new modules
- Simple solutions over clever ones
- Explicit code over magic abstractions
- Boring technology over exciting technology

## Dependency Management

Every dependency is code you don't control and can't easily modify.

**Before adding a dependency:**
1. Can we implement this ourselves in <100 lines?
2. Is this dependency actively maintained?
3. Does it have minimal transitive dependencies?
4. Do we trust the maintainer with our users' security?

**Especially cautious about:**
- Cryptography libraries (use well-audited standards only)
- Network code (attack surface)
- Dependencies that pull in large dep trees

## Abstraction Discipline

Abstraction is a tool for managing complexity, not a goal in itself.

**Before creating an abstraction:**
1. Do we have 3+ concrete use cases?
2. Is the pattern actually stable?
3. Does it make the code simpler, or just more indirect?

**Signs of over-abstraction:**
- Wrappers around wrappers
- Abstractions with only one implementation
- "Future-proofing" for scenarios that may never happen
- Framework-like code in an application

**Remember:** It's easier to add abstraction later than to remove it once code depends on it.

## Code Review Standards

Code review should enforce these principles:

**Block merges on:**
- Known architectural issues
- Unnecessary complexity
- Unaddressed technical debt
- Missing error handling in critical paths
- Cryptographic or privacy bugs

**Encourage:**
- Simplification
- Code deletion
- Direct solutions over clever ones
- Questions about whether features are necessary

## Why These Rules?

This project builds infrastructure for agent autonomy. If we:
- Mess up cryptography → agents lose privacy
- Create brittle architecture → agents lose reliability
- Accumulate complexity → agents (and humans) can't maintain it
- Add unnecessary features → attack surface grows

We follow TigerBeetle, Zig, and NASA's approach: **Do it right the first time, or don't do it at all.**

---

*These principles apply to all code in this project. Agents and humans contributing must follow them.*
