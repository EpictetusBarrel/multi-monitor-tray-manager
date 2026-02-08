import { fireEvent, render, screen, waitFor } from '@solidjs/testing-library';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import App from './App';
import * as api from './lib/api';

// Mock the API module
vi.mock('./lib/api', () => ({
  fetchMonitors: vi.fn(),
  setPrimaryMonitor: vi.fn(),
  quitApp: vi.fn(),
}));

// Mock Tauri API for Header component
vi.mock('@tauri-apps/api/app', () => ({
  getName: vi.fn(() => Promise.resolve('Test App')),
  getVersion: vi.fn(() => Promise.resolve('1.0.0')),
}));

describe('App', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders header and footer', async () => {
    vi.mocked(api.fetchMonitors).mockResolvedValue([]);

    render(() => <App />);

    await waitFor(() => {
      expect(screen.getByTitle('Quit App')).toBeInTheDocument();
    });
  });

  it('loads and displays monitors', async () => {
    const mockMonitors = [
      {
        id: '1',
        name: 'Display 1',
        is_primary: true,
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
      },
    ];

    vi.mocked(api.fetchMonitors).mockResolvedValue(mockMonitors);

    render(() => <App />);

    await waitFor(() => {
      expect(screen.getByText('Display 1')).toBeInTheDocument();
    });
  });

  it('handles setting primary monitor successfully', async () => {
    const mockMonitors = [
      {
        id: '1',
        name: 'Display 1',
        is_primary: true,
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
      },
      {
        id: '2',
        name: 'Display 2',
        is_primary: false,
        x: 1920,
        y: 0,
        width: 1920,
        height: 1080,
      },
    ];

    vi.mocked(api.fetchMonitors).mockResolvedValue(mockMonitors);
    vi.mocked(api.setPrimaryMonitor).mockResolvedValue(undefined);

    render(() => <App />);

    await waitFor(() => {
      expect(screen.getByText('Display 2')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Display 2'));

    await waitFor(() => {
      expect(api.setPrimaryMonitor).toHaveBeenCalledWith('2');
    });
  });

  it('handles error when setting primary monitor fails', async () => {
    const mockMonitors = [
      {
        id: '1',
        name: 'Display 1',
        is_primary: false,
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
      },
    ];

    vi.mocked(api.fetchMonitors).mockResolvedValue(mockMonitors);
    vi.mocked(api.setPrimaryMonitor).mockRejectedValue(new Error('Failed'));

    render(() => <App />);

    await waitFor(() => {
      expect(screen.getByText('Display 1')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Display 1'));

    await waitFor(() => {
      expect(api.setPrimaryMonitor).toHaveBeenCalledWith('1');
    });
  });
});
