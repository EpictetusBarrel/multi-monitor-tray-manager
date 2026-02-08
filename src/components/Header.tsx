import { getName, getVersion } from '@tauri-apps/api/app';
import { Component, createResource } from 'solid-js';

export const Header: Component = () => {
  const [name] = createResource(getName);
  const [version] = createResource(getVersion);

  return (
    <header class="header">
      <h1 class="header-title">
        {name() || 'Multi-monitor Tray Manager'}
        <span class="header-version">v{version()}</span>
      </h1>
    </header>
  );
};
