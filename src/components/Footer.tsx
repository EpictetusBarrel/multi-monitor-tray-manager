import { LogOut, RefreshCw, Settings } from 'lucide-solid';
import { Component, Show } from 'solid-js';

type Props = {
  onQuit: () => void;
  onRefresh: () => void;
  onSettings: () => void;
  showRefresh: boolean;
  showSettings: boolean;
  isSettingsOpen: boolean;
  loading: boolean;
};

export const Footer: Component<Props> = (props) => {
  return (
    <div class="footer">
      <Show when={props.showRefresh}>
        <button
          class="icon-btn refresh"
          onClick={() => props.onRefresh()}
          disabled={props.loading}
          title="Refresh"
        >
          <RefreshCw size={20} class={props.loading ? 'spin' : ''} />
        </button>
      </Show>
      <Show when={props.showSettings}>
        <button
          class={`icon-btn ${props.isSettingsOpen ? 'active' : ''}`}
          onClick={() => props.onSettings()}
          title="Settings"
        >
          <Settings size={20} />
        </button>
      </Show>
      <button class="icon-btn" onClick={() => props.onQuit()} title="Quit App">
        <LogOut size={20} />
      </button>
    </div>
  );
};
