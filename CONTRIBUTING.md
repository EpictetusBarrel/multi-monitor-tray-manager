# Contributing to Multi-monitor Tray Manager

Thanks for your interest in contributing! This guide will help you get started.

## Code of Conduct

We're committed to a friendly and respectful community:

- Be respectful and welcoming.
- Give constructive feedback.
- Focus on what's best for the project.
- Show empathy to others.

## How Can I Contribute?

### Reporting Bugs

Before reporting, check if the bug is already documented.

**Please include:**

- App version
- Windows version
- Monitor setup (number, arrangement, resolutions)
- Steps to reproduce
- Expected vs actual behavior
- Screenshots (if helpful)
- Error messages / logs

You can use this template:

```markdown
**App Version**:
**Windows Version**:
**Monitor Setup**:

**Description**

**Steps to Reproduce**

**Expected Behavior**

**Actual Behavior**

**Screenshots**

**Additional Context**
```

### Suggesting Enhancements

We love new ideas! Open an issue with:

- A clear description of the enhancement.
- Why it would be useful.
- How it could work (if you have ideas).
- Examples from other apps (if applicable).

### Pull Requests

1. **Fork** the repo.
2. **Create a branch** from `main`:  
   `git checkout -b feature/your-feature-name`
3. **Make your changes**.
4. **Test thoroughly** – see [TESTING.md](./TESTING.md).
5. **Commit** with a clear message (see below).
6. **Push** to your fork.
7. **Open a PR** with:
   - A descriptive title and summary.
   - Link to related issues.
   - Screenshots/videos for UI changes.
   - Test results.

## Development Setup

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (20+)
- [pnpm](https://pnpm.io/)
- Git

### Quick Start

```bash
# Clone your fork
git clone https://github.com/EpictetusBarrel/multi-monitor-tray-manager.git
cd multi-monitor-tray-manager

# Add upstream remote
git remote add upstream https://github.com/EpictetusBarrel/multi-monitor-tray-manager.git

# Install dependencies
pnpm install

# Run dev mode
pnpm tauri:dev
```

### Project Structure

```
multi-monitor-tray-manager/
├── src/                # Frontend (SolidJS)
├── src-tauri/          # Backend (Rust)
├── .github/            # GitHub workflows
├── README.md
├── TESTING.md
└── CONTRIBUTING.md
```

## Coding Standards

### Rust

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).
- Format with `cargo fmt`.
- Lint with `cargo clippy` and fix warnings.
- Comment non‑obvious logic.
- Avoid `unwrap()` in production code; handle errors properly.

Example:

```rust
/// Enumerate all active displays.
pub fn enumerate_displays() -> Result<Vec<DisplayInfo>, String> {
    // ...
}
```

### TypeScript / SolidJS

- Use TypeScript strictly – no `any` unless absolutely necessary.
- Keep components small and functional.
- Use signals for reactive state.
- Add JSDoc comments for complex functions.

Example:

```typescript
/** Fetch monitors from the backend. */
async function fetchMonitors(): Promise<DisplayInfo[]> {
  return await invoke('get_monitors');
}
```

### Commit Messages

Use the conventional commit format:

```
<type>: <short description>

[optional body]

[optional footer]
```

**Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`.

Good: `feat: add auto‑refresh on display change`  
Bad: `fixed stuff`

## Testing

Before submitting a PR, ensure:

- The code compiles (`cargo check`, `cargo build`).
- Your change works as intended.
- Existing functionality still works (no regressions).
- If possible, test with multiple monitors (see [TESTING.md](./TESTING.md) for detailed scenarios).
- Add unit/integration tests for new code.

## Documentation

When adding features:

- Update the README if it's user‑facing.
- Update the CHANGELOG.
- Comment complex code sections.
- Keep existing documentation consistent.

## Areas for Contribution

We especially welcome help in these areas:

### High Priority

- 🐛 Bug fixes (multi‑monitor edge cases)
- 🧪 Test coverage (unit/integration tests)
- 📝 Documentation improvements
- ♿ Accessibility

### Medium Priority

- 🎨 UI/UX enhancements
- 🔄 Auto‑refresh on display change events
- 📛 Better monitor names (EDID parsing)
- ⌨️ Keyboard shortcuts / hotkeys

### Future Ideas

- 🖼️ Visual monitor layout preview
- 🌐 Internationalization
- 🎨 Themes / customization
- 📊 Monitor profiles

## Getting Help

If you're stuck:

1. Check the [README](./README.md) and [TESTING.md](./TESTING.md).
2. Search existing issues and discussions.
3. Ask in [GitHub Discussions](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/discussions).
4. Open an issue with the `question` label.

## Review Process

1. **Automated checks** run on your PR (build & tests).
2. A maintainer will review the code and may request changes.
3. After addressing feedback, the PR is approved and merged.
4. Your contribution will be part of the next release!

We aim to review PRs within a week.

## Recognition

Contributors are:

- Listed in the project's acknowledgments.
- Credited in release notes.
- Added to GitHub's contributors list.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](./LICENSE).

## Questions?

Feel free to:

- Open a [Discussion](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/discussions).
- Create an issue with `question`.

---

**Thank you for helping make Multi-monitor Tray Manager better!** ♥️
