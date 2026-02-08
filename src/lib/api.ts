import { invoke } from '@tauri-apps/api/core';
import { type DisplayInfo } from '../types';

export const fetchMonitors = async (): Promise<DisplayInfo[]> => await invoke('get_monitors');

export const setPrimaryMonitor = async (id: string): Promise<void> =>
  await invoke('set_primary_monitor', { id });

export const quitApp = async (): Promise<void> => await invoke('quit_app');
