import '@testing-library/jest-dom';

// Polyfill for Element.animate() which is not available in jsdom
// This is needed for solid-toast animations
if (typeof Element !== 'undefined') {
  Element.prototype.animate =
    Element.prototype.animate ||
    function () {
      return {
        cancel: () => {},
        finish: () => {},
        pause: () => {},
        play: () => {},
        reverse: () => {},
        updatePlaybackRate: () => {},
        persist: () => {},
        commitStyles: () => {},
        addEventListener: () => {},
        removeEventListener: () => {},
        dispatchEvent: () => true,
        onfinish: null,
        oncancel: null,
        onremove: null,
        playbackRate: 1,
        playState: 'finished',
        replaceState: 'active',
        pending: false,
        ready: Promise.resolve(),
        finished: Promise.resolve(),
        effect: null,
        timeline: null,
        startTime: 0,
        currentTime: 0,
        id: '',
      };
    };
}

// Suppress console.error during tests to keep output clean
// These errors are intentionally triggered when testing error paths
const originalError = console.error;
beforeAll(() => {
  console.error = (...args: unknown[]) => {
    const message = String(args[0]);
    // Only suppress expected error messages from tests
    if (
      message.includes('Failed to check autostart') ||
      message.includes('Failed to toggle autostart') ||
      message.includes('Error: Failed')
    ) {
      return;
    }
    // Log unexpected errors
    originalError.apply(console, args);
  };
});

afterAll(() => {
  console.error = originalError;
});
