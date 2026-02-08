import { createResource, createSignal, Show } from 'solid-js';
import toast, { Toaster } from 'solid-toast';
import './App.css';
import { Footer } from './components/Footer';
import { Header } from './components/Header';
import { MonitorList } from './components/MonitorList';
import { Settings } from './components/Settings';
import { fetchMonitors, quitApp, setPrimaryMonitor } from './lib/api';

function App() {
  const [monitors, { refetch }] = createResource(fetchMonitors);
  const [showSettings, setShowSettings] = createSignal(false);

  async function handleSetPrimary(id: string) {
    try {
      await setPrimaryMonitor(id);
      toast.success('Primary monitor updated');
      setTimeout(refetch, 1000);
    } catch (e) {
      console.error(e);
      toast.error('Failed to set primary monitor. Please try again.');
    }
  }

  return (
    <div class="container">
      <Toaster position="bottom-center" />
      <Header />

      <Show when={!showSettings()} fallback={<Settings />}>
        <MonitorList
          monitors={monitors() || []}
          loading={monitors.loading}
          error={monitors.error}
          onSetPrimary={handleSetPrimary}
        />
      </Show>

      <Footer
        onRefresh={() => refetch()}
        onQuit={quitApp}
        onSettings={() => setShowSettings(!showSettings())}
        showRefresh={!showSettings()}
        showSettings={true}
        isSettingsOpen={showSettings()}
        loading={monitors.loading}
      />
    </div>
  );
}

export default App;
