import { visitOptions, type PageComponent } from '@halogenhq/core';
import type { Plugin } from 'vue';
import { createApp, createSSRApp, h, type App, type Component } from 'vue';
import IdlePrompt from '@/components/idle-prompt.vue';
import LeavePrompt from '@/components/leave-prompt.vue';
import PasswordConfirmationPrompt from '@/components/password-confirmation-prompt.vue';
import Toasts from '@/components/toasts.vue';
import { isHalogenPage, pages } from '@/lib/pages';
import { providePanel } from '@/lib/panel-context';

const loaded = new Map<PageComponent, Component>();

// `name` is such as `Halogen/Resources/Index`. A page that has loaded comes without another `import()`, which the
// browser answers in a later task: the answer of a reload that lands before it would take the place of a visit that
// changes the page's URL or props, as Inertia keeps the last page that it is given.
export async function halogenPage(name: string): Promise<Component> {
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    const made = loaded.get(name);
    if (made) return made;
    const { default: page } = await pages[name]();
    loaded.set(name, page);
    return page;
}

type Setup = { el: HTMLElement | null; App: Component; props: object; plugin: Plugin };

// What the browser (`app.ts`) and the server (`ssr.ts`) both start Inertia with, since the browser takes over the tree
// that the server rendered.
export const appOptions = {
    title: (title: string) => title,
    defaults: { visitOptions },
    setup: ({ el, App, props, plugin }: Setup): App => {
        const root = {
            render: () => [h(App, props), h(Toasts), h(LeavePrompt), h(IdlePrompt), h(PasswordConfirmationPrompt)],
        };
        const app = !el || el.hasAttribute('data-server-rendered') ? createSSRApp(root) : createApp(root);
        app.use(plugin);
        providePanel(app);
        if (el) app.mount(el);
        // Vue logs what a part throws and draws a hole in its place. The server's render of the page fails instead.
        else app.config.throwUnhandledErrorInProduction = true;
        return app;
    },
};
