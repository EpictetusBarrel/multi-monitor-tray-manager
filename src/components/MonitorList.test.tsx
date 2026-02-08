import { fireEvent, render, screen } from '@solidjs/testing-library';
import { describe, expect, it, vi } from 'vitest';
import { DisplayInfo } from '../types';
import { MonitorList } from './MonitorList';

describe('MonitorList', () => {
  const mockMonitors: DisplayInfo[] = [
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

  it('renders error state', () => {
    render(() => (
      <MonitorList monitors={[]} loading={false} error={'Some error'} onSetPrimary={() => {}} />
    ));
    expect(screen.getByText('Error: Some error')).toBeInTheDocument();
  });

  it('renders monitors', () => {
    render(() => (
      <MonitorList monitors={mockMonitors} loading={false} error={null} onSetPrimary={() => {}} />
    ));
    expect(screen.getByText('Display 1')).toBeInTheDocument();
    expect(screen.getByText('Display 2')).toBeInTheDocument();
    const primaryItem = screen.getByText('Display 1').closest('.monitor-item');
    expect(primaryItem).toHaveClass('primary');
  });

  it('calls onSetPrimary when clicking non-primary monitor', () => {
    const onSetPrimary = vi.fn();
    render(() => (
      <MonitorList
        monitors={mockMonitors}
        loading={false}
        error={null}
        onSetPrimary={onSetPrimary}
      />
    ));

    fireEvent.click(screen.getByText('Display 2'));
    expect(onSetPrimary).toHaveBeenCalledWith('2');
  });

  it('does not call onSetPrimary when clicking primary monitor', () => {
    const onSetPrimary = vi.fn();
    render(() => (
      <MonitorList
        monitors={mockMonitors}
        loading={false}
        error={null}
        onSetPrimary={onSetPrimary}
      />
    ));

    fireEvent.click(screen.getByText('Display 1'));
    expect(onSetPrimary).not.toHaveBeenCalled();
  });
});
