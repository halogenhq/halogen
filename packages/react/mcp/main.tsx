import '@/css/app.css';
import { directionOf, translator } from '@halogenhq/core';
import {
    connectToMcpClient,
    mcpHttpClient,
    mcpPanel,
    openThroughClient,
    readMcpDocument,
} from '@halogenhq/core/mcp-screen';
import { createInertiaApp } from '@inertiajs/react';
import { App } from '@modelcontextprotocol/ext-apps';
import { McpScreenCard } from '@/components/screens/mcp-screen';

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
            props: { errors: {}, panel, auth: { user: null } } as never,
            version: null,
            flash: {},
            rescuedProps: [],
            rememberedState: {},
        },
        http: mcpHttpClient(screen),
        resolve: () => () => <McpScreenCard answer={screen} isStale={answer.status === 'stale'} />,
    });
}
