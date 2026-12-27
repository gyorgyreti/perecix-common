import type { Preview } from '@storybook/svelte-vite';
import '../ui/base.css';
import './preview.css';

const preview: Preview = {
  tags: ['autodocs'],
  initialGlobals: { theme: 'light' },
  globalTypes: {
    theme: {
      description: 'Theme',
      toolbar: { icon: 'mirror', dynamicTitle: true, items: [{ value: 'light', title: 'Light' }, { value: 'dark', title: 'Dark' }] },
    },
  },
  decorators: [
    (story, { globals }) => {
      document.documentElement.dataset.theme = globals.theme;
      return story();
    },
  ],
  parameters: {
    // The themes have their own background.
    backgrounds: { disabled: true },
    controls: { expanded: true },
  },
};
export default preview;
