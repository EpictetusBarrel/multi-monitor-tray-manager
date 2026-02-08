import { fireEvent, render, screen, waitFor } from '@solidjs/testing-library';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { Settings } from './Settings';

// Mock Tauri autostart plugin
const mockIsEnabled = vi.fn();
const mockEnable = vi.fn();
const mockDisable = vi.fn();

vi.mock('@tauri-apps/plugin-autostart', () => ({
  isEnabled: () => mockIsEnabled(),
  enable: () => mockEnable(),
  disable: () => mockDisable(),
}));

describe('Settings', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('loads autostart status on mount', async () => {
    mockIsEnabled.mockResolvedValue(true);

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Enabled')).toBeInTheDocument();
    });
  });

  it('displays disabled status when autostart is off', async () => {
    mockIsEnabled.mockResolvedValue(false);

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });
  });

  it('enables autostart when toggle is clicked while disabled', async () => {
    mockIsEnabled.mockResolvedValue(false);
    mockEnable.mockResolvedValue(undefined);

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });

    const checkbox = screen.getByRole('checkbox');
    fireEvent.change(checkbox, { target: { checked: true } });

    await waitFor(() => {
      expect(mockEnable).toHaveBeenCalled();
      expect(screen.getByText('Enabled')).toBeInTheDocument();
    });
  });

  it('disables autostart when toggle is clicked while enabled', async () => {
    mockIsEnabled.mockResolvedValue(true);
    mockDisable.mockResolvedValue(undefined);

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Enabled')).toBeInTheDocument();
    });

    const checkbox = screen.getByRole('checkbox');
    fireEvent.change(checkbox, { target: { checked: false } });

    await waitFor(() => {
      expect(mockDisable).toHaveBeenCalled();
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });
  });

  it('handles error when checking autostart status fails', async () => {
    mockIsEnabled.mockRejectedValue(new Error('Failed to check'));

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });
  });

  it('handles error when toggling autostart fails', async () => {
    mockIsEnabled.mockResolvedValue(false);
    mockEnable.mockRejectedValue(new Error('Failed to enable'));

    render(() => <Settings />);

    await waitFor(() => {
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });

    const checkbox = screen.getByRole('checkbox');
    fireEvent.change(checkbox, { target: { checked: true } });

    await waitFor(() => {
      expect(mockEnable).toHaveBeenCalled();
      // Should remain disabled after error
      expect(screen.getByText('Disabled')).toBeInTheDocument();
    });
  });
});
