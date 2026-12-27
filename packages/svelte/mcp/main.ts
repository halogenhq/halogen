import '@/css/app.css';
import { directionOf, translator } from '@halogenhq/core';
import {
    connectToMcpClient,
    mcpHttpClient,
    mcpPanel,
    openThroughClient,
    readMcpDocument,
} from '@halogenhq/core/mcp-screen';
import { createInertiaApp, type ResolvedComponent } from '@inertiajs/svelte';
import { App } from '@modelcontextprotocol/ext-apps';
import { mount } from 'svelte';
import { providePanel } from '@/lib/panel-context.svelte';
import McpScreenCard from '@/components/screens/mcp-screen.svelte';

const served = readMcpDocument();
const client = connectToMcpClient(App, served);
const answer = await client.answer;

if (answer.status === 'failed') {
    document.getElementById('app')!.hidden = true;
} else {
    const { screen } = answer;
    const panel = mcpPanel(screen, served);
    document.documentElement.lang = screen.panel.locale;
    document.documentElement.dir = directionOf(translator({ panel }));
    openThroughClient(client.open, screen.panel.url);
    await createInertiaApp({
        // The frame has no address of its own, and Inertia's router gives its page back the one that it has.
        page: {
            component: 'McpScreen',
            url: window.location.href,
            props: {
                errors: {},
                panel,
                auth: { user: null },
                answer: screen,
                isStale: answer.status === 'stale',
            } as never,
            version: null,
            flash: {},
            rescuedProps: [],
            rememberedState: {},
        },
        http: mcpHttpClient(screen),
        resolve: () => ({ default: McpScreenCard }) as unknown as ResolvedComponent,
        setup({ el, App, props }) {
            mount(App, { target: el!, props, context: providePanel() });
        },
    });
}
