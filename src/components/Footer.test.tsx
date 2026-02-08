import { render, screen, fireEvent } from '@solidjs/testing-library';
import { describe, it, expect, vi } from 'vitest';
import { Footer } from './Footer';

describe('Footer', () => {
  const defaultProps = {
    onQuit: vi.fn(),
    onRefresh: vi.fn(),
    onSettings: vi.fn(),
    showRefresh: false,
    showSettings: false,
    isSettingsOpen: false,
    loading: false,
  };

  it('renders quit button', () => {
    const onQuit = vi.fn();
    render(() => <Footer {...defaultProps} onQuit={onQuit} />);

    const quitButton = screen.getByTitle('Quit App');
    expect(quitButton).toBeInTheDocument();
  });

  it('calls onQuit when quit button is clicked', () => {
    const onQuit = vi.fn();
    render(() => <Footer {...defaultProps} onQuit={onQuit} />);

    fireEvent.click(screen.getByTitle('Quit App'));
    expect(onQuit).toHaveBeenCalledTimes(1);
  });

  it('shows refresh button when showRefresh is true', () => {
    const onRefresh = vi.fn();
    render(() => <Footer {...defaultProps} onRefresh={onRefresh} showRefresh={true} />);

    const refreshButton = screen.getByTitle('Refresh');
    expect(refreshButton).toBeInTheDocument();
  });

  it('hides refresh button when showRefresh is false', () => {
    render(() => <Footer {...defaultProps} showRefresh={false} />);

    expect(screen.queryByTitle('Refresh')).not.toBeInTheDocument();
  });

  it('calls onRefresh when refresh button is clicked', () => {
    const onRefresh = vi.fn();
    render(() => <Footer {...defaultProps} onRefresh={onRefresh} showRefresh={true} />);

    fireEvent.click(screen.getByTitle('Refresh'));
    expect(onRefresh).toHaveBeenCalledTimes(1);
  });

  it('disables refresh button when loading', () => {
    const onRefresh = vi.fn();
    render(() => (
      <Footer {...defaultProps} onRefresh={onRefresh} showRefresh={true} loading={true} />
    ));

    const refreshButton = screen.getByTitle('Refresh');
    expect(refreshButton).toBeDisabled();
  });

  it('shows settings button when showSettings is true', () => {
    const onSettings = vi.fn();
    render(() => <Footer {...defaultProps} onSettings={onSettings} showSettings={true} />);

    const settingsButton = screen.getByTitle('Settings');
    expect(settingsButton).toBeInTheDocument();
  });

  it('calls onSettings when settings button is clicked', () => {
    const onSettings = vi.fn();
    render(() => <Footer {...defaultProps} onSettings={onSettings} showSettings={true} />);

    fireEvent.click(screen.getByTitle('Settings'));
    expect(onSettings).toHaveBeenCalledTimes(1);
  });

  it('applies active class to settings button when isSettingsOpen is true', () => {
    render(() => <Footer {...defaultProps} showSettings={true} isSettingsOpen={true} />);

    const settingsButton = screen.getByTitle('Settings');
    expect(settingsButton).toHaveClass('active');
  });
});
