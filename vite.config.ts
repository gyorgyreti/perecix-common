// Only for the Storybook: the apps build the parts with their own.
import { svelte, vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({ plugins: [svelte({ preprocess: vitePreprocess() })] });
