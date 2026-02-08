import { Monitor } from 'lucide-solid';
import { Component, For, Show } from 'solid-js';
import { DisplayInfo } from '../types';

type Props = {
  monitors: DisplayInfo[];
  loading: boolean;
  error: string | null;
  onSetPrimary: (id: string) => void;
};

export const MonitorList: Component<Props> = (props) => {
  return (
    <div class="monitor-list">
      <Show when={props.error}>
        <p style={{ color: 'red' }}>Error: {String(props.error)}</p>
      </Show>
      <For each={props.monitors} fallback={<div>:(</div>}>
        {(monitor) => (
          <div
            class={`monitor-item ${monitor.is_primary ? 'primary' : ''}`}
            onClick={() => !monitor.is_primary && props.onSetPrimary(monitor.id)}
          >
            <div class="monitor-info">
              <span class="monitor-name">
                <Monitor class="monitor-icon" size={16} />
                {monitor.name || 'Unknown Display'}
              </span>
              <div class="monitor-res">
                {monitor.width}x{monitor.height}
              </div>
            </div>
          </div>
        )}
      </For>
    </div>
  );
};
