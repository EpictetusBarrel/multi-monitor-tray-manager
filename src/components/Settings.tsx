import { Component, createSignal, onMount } from 'solid-js';
import { isEnabled, enable, disable } from '@tauri-apps/plugin-autostart';
import toast from 'solid-toast';

export const Settings: Component = () => {
  const [autostartEnabled, setAutostartEnabled] = createSignal(false);

  onMount(async () => {
    try {
      const enabled = await isEnabled();
      setAutostartEnabled(enabled);
    } catch (e) {
      console.error('Failed to check autostart status:', e);
      toast.error('Failed to check autostart status');
    }
  });

  const toggleAutostart = async () => {
    try {
      if (autostartEnabled()) {
        await disable();
        setAutostartEnabled(false);
        toast.success('Auto start disabled');
      } else {
        await enable();
        setAutostartEnabled(true);
        toast.success('Auto start enabled');
      }
    } catch (e) {
      console.error('Failed to toggle autostart:', e);
      toast.error('Failed to toggle autostart');
    }
  };

  return (
    <div class="settings-panel">
      <div class="setting-item">
        <div class="setting-info">
          <span class="setting-title">Auto start on boot</span>
          <span class="setting-desc">Launch the application automatically when you log in</span>
        </div>
        <div class="setting-control">
          <label class="toggle-switch">
            <input type="checkbox" checked={autostartEnabled()} onChange={toggleAutostart} />
            <span class="slider" />
          </label>
          <span class="setting-status">{autostartEnabled() ? 'Enabled' : 'Disabled'}</span>
        </div>
      </div>
    </div>
  );
};
