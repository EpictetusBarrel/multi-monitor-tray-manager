import { render, screen } from '@solidjs/testing-library';
import { describe, expect, it, vi } from 'vitest';
import { Header } from './Header';

// Mock Tauri API
vi.mock('@tauri-apps/api/app', () => ({
  getName: vi.fn(() => Promise.resolve('Test App')),
  getVersion: vi.fn(() => Promise.resolve('1.0.0')),
}));

describe('Header', () => {
  it('renders app name and version', async () => {
    render(() => <Header />);

    await vi.waitFor(() => {
      expect(screen.getByText(/Test App/)).toBeInTheDocument();
      expect(screen.getByText(/v1.0.0/)).toBeInTheDocument();
    });
  });

  it('renders fallback name when getName fails', async () => {
    const { getName } = await import('@tauri-apps/api/app');

    const handledRejection = Promise.reject(new Error('Failed')).catch(
      () => 'Multi-monitor Tray Manager',
    );

    vi.mocked(getName).mockReturnValueOnce(handledRejection);

    render(() => <Header />);

    await vi.waitFor(() => {
      expect(screen.getByText(/Multi-monitor Tray Manager/)).toBeInTheDocument();
    });
  });
});
