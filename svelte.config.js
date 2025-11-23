import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
  compilerOptions: {
    // Enable Svelte 5 compatibility mode for now
    // This allows using the old component API while migrating
    compatibility: {
      componentApi: 4, // Use Svelte 4 component API for compatibility
    },
  },
};
