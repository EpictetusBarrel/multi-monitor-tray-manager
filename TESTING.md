# Testing Guide for Multi-monitor Tray Manager

This guide helps you verify that Multi-monitor Tray Manager works correctly, either manually or via automated tests.

## Prerequisites

- Windows 10 or 11
- At least two monitors (for meaningful testing)
- Node.js and pnpm installed
- Rust toolchain installed

## Running the Application

### Development Mode

```bash
# Install frontend dependencies
pnpm install

# Start the app with hot reload
pnpm tauri:dev
```

### Production Build

```bash
# Build the app
pnpm tauri:build

# The installer lands in src-tauri/target/release/bundle/
```

## Manual Test Scenarios

### 1. Monitor Enumeration

Make sure all monitors are detected.

1. Click the tray icon to open the popup.
2. Verify that every connected monitor appears in the list.
3. One monitor should have a blue border around it.
4. Check that the resolution shown for each is correct.

### 2. Basic Primary Monitor Switching (2 Monitors)

Test switching between two monitors.

**Setup:** Two monitors side by side.

1. Note which monitor is currently primary.
2. Open the popup and click the other monitor.
3. Wait for a brief flicker (Windows applying changes).
4. Click **Refresh** to update the list.
5. The selected monitor should now have a blue border around it.
6. Ensure the other monitor's position adjusts correctly (no weird offsets).

### 3. Multi‑Monitor Setup (3+ Monitors)

Check coordinate rebasing with three or more monitors.

**Setup:** Three or more monitors in any arrangement.

1. Open Windows Display Settings and note the arrangement.
2. Use Multi-monitor Tray Manager to switch primary to a different monitor.
3. Verify that all monitors stay accessible and keep their relative positions (e.g., if monitor B was right of A, it should still be right of A).
4. Switch to a third monitor as primary and confirm again.

### 4. Non‑Standard Arrangements

Test with vertical stacks or L‑shapes.

1. Arrange monitors vertically or in an L‑shape using Windows Display Settings.
2. Switch primary monitor using Multi-monitor Tray Manager.
3. The arrangement should stay exactly the same; no monitor should jump to an unexpected location.

### 5. Already Primary Monitor Selection

Clicking the current primary should do nothing.

1. Open the popup.
2. Click the monitor already marked with blue border around it.
3. There should be no screen flicker, no changes, and no errors.

### 6. Monitor Disconnection / Connection

Test handling of monitors being unplugged.

1. With the app open, physically disconnect a monitor (or disable it in Windows).
2. Click **Refresh** – the list should update, removing the missing monitor.
3. Reconnect the monitor (or re‑enable).
4. Click **Refresh** – the monitor should reappear.

The app should not crash.

### 7. Tray Icon & Popup Behavior

Check basic UI interactions.

1. Click the tray icon → popup appears.
2. Click the tray icon again → popup hides.
3. Click the tray icon to show it, then click outside the popup → it auto‑hides.
4. Right‑click the tray icon → verify any context menu (if present) works.

### 8. Auto Start on Boot

Verify that the application can be configured to start automatically.

1. Open the Settings panel (click the gear icon).
2. Toggle "Auto start on boot" to **ON**.
3. Restart your computer (or sign out and sign back in).
4. Verify that Multi-monitor Tray Manager starts automatically and appears in the tray.
5. Toggle "Auto start on boot" to **OFF**.
6. Restart and verify that the app does **not** start.

### 9. CLI Commands

Verify command-line functionality.

1. Open a terminal (PowerShell or Command Prompt).
2. Navigate to the installation directory or use the portable exe.
3. Run `multi-monitor-tray-manager.exe --list-monitors`.
   - Expect: JSON output listing all monitors.
4. Run `multi-monitor-tray-manager.exe --set-primary "DISPLAY_ID"` (replace with a valid ID from step 3).
   - Expect: Primary monitor changes to the specified display.
5. Run `multi-monitor-tray-manager.exe --help`.
   - Expect: Help message showing available commands.

## Performance Expectations

- **Monitor enumeration:** < 100 ms even with 4+ monitors.
- **Switching:** 1‑2 seconds (including Windows processing).
- UI should provide feedback (e.g., disabling buttons) during the operation.

## Common Issues & Debugging

| Issue                       | What to check                                                     |
| --------------------------- | ----------------------------------------------------------------- |
| Monitor switch doesn't work | Check Windows Display Settings; try switching manually.           |
| Generic monitor names       | Normal – resolution helps identification.                         |
| Popup in wrong location     | Tray icon position might be off; adjust Windows taskbar settings. |
| App won't start             | Ensure Windows version, check antivirus.                          |

## Test Completion Checklist

- [ ] All monitors detected correctly
- [ ] Primary monitor switches successfully
- [ ] Coordinate rebasing works correctly with 2+ monitors
- [ ] No‑op when clicking current primary
- [ ] Tray icon and popup behavior works correctly
- [ ] App doesn't crash on monitor disconnect
- [ ] UI is responsive and clear
- [ ] Auto start works as expected
- [ ] CLI commands function correctly

## Automated Testing

We have unit tests for both frontend and backend.

### Frontend Tests

Run with:

```bash
pnpm test
```

### Backend Tests

Run with:

```bash
cd src-tauri
cargo test
```

## Reporting Issues

If you find a bug, please include:

- App version
- Windows version
- Number and arrangement of monitors
- Monitor resolutions
- Steps to reproduce
- Expected vs actual behavior
- Any error messages from the app
- Relevant Windows Event Viewer logs (if applicable)
