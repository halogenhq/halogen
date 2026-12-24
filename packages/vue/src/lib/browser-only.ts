import { h } from 'vue';

// Takes the place, in the server's bundle, of the modules that only a browser runs (`vite.ssr.config.ts`).
export default () => h('div');
