// @vitest-environment jsdom
import { runDiscussions } from '@halogenhq/conformance';
import { vi } from 'vitest';
import { mount } from '@/test/mount-scene';

// jsdom's events aren't trusted, so the text field's adapter reports what a scenario types as a program's edit, which
// never opens the menu. In a browser a person's typing is trusted; here the adapter reports it as theirs.
vi.mock('@ui-sdk/svelte/trigger-menu', async (original) => {
    const menu = await original<typeof import('@ui-sdk/svelte/trigger-menu')>();
    return {
        ...menu,
        textFieldAdapter: (element: HTMLTextAreaElement) => {
            const adapter = menu.textFieldAdapter(element);
            return Object.assign(Object.create(adapter) as typeof adapter, {
                subscribe: (listener: Parameters<typeof adapter.subscribe>[0]) =>
                    adapter.subscribe((change) =>
                        listener(change.type === 'input' ? { ...change, user: true } : change),
                    ),
            });
        },
    };
});

runDiscussions({ mount });
