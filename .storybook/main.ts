import type { StorybookConfig } from '@storybook/svelte-vite';
import { fileURLToPath } from 'node:url';

const config: StorybookConfig = {
  framework: '@storybook/svelte-vite',
  stories: ['../stories/**/*.stories.svelte'],
  addons: ['@storybook/addon-docs'],
  core: { disableTelemetry: true },
  viteFinal: async (vite) => {
    const { mergeConfig } = await import('vite');
    // There is no Tauri in the browser: the right-click menu only gets into the Actions panel.
    return mergeConfig(vite, { resolve: { alias: { '@tauri-apps/api/menu': fileURLToPath(new URL('./tauri-menu.ts', import.meta.url)) } } });
  },
};
export default config;
