// @vitest-environment jsdom
import { screen, waitFor } from '@testing-library/vue';
import { defineComponent, h, ref } from 'vue';
import { cleanup, render } from '@/test/draw';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DiscussionComposer from '@/components/discussions/discussion-composer.vue';

const requests = vi.hoisted(() => ({ searchMentionUsers: vi.fn() }));

vi.mock('@halogenhq/core/discussions', async (original) => ({
    ...(await original<typeof import('@halogenhq/core/discussions')>()),
    searchMentionUsers: requests.searchMentionUsers,
}));

// jsdom's events aren't trusted, so the text field's adapter reports what user-event types as a program's edit, which
// never opens the menu. In a browser a person's typing is trusted; here the adapter reports it as theirs.
vi.mock('@ui-sdk/vue/trigger-menu', async (original) => {
    const menu = await original<typeof import('@ui-sdk/vue/trigger-menu')>();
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

afterEach(cleanup);
beforeEach(() => {
    vi.clearAllMocks();
    requests.searchMentionUsers.mockImplementation(async (_url: string, search: string) =>
        [
            { id: 2, name: 'Minh Nguyen' },
            { id: 3, name: 'Mia Lund' },
        ].filter((user) => user.name.toLowerCase().includes(search.toLowerCase())),
    );
});

type Send = (body: string, mentions: Array<number | string>) => Promise<boolean>;

const Composer = defineComponent(
    ({ send }: { send: Send }) => {
        const value = ref('');
        return () =>
            h(DiscussionComposer, {
                url: '/admin/posts/1/discussion',
                modelValue: value.value,
                'onUpdate:modelValue': (next: string) => (value.value = next),
                send,
                label: 'Message',
                placeholder: 'Write a message',
                submitLabel: 'Send',
            });
    },
    { props: ['send'] },
);

describe('DiscussionComposer', () => {
    it('mentions a user the server finds after @, inserts the name, and sends whom it mentions', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => h(Composer, { send }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.click(box);
        expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true');
        await user.keyboard('Ask @mi');
        expect(await screen.findByRole('option', { name: 'Minh Nguyen' })).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Mia Lund' })).toBeTruthy();
        expect(requests.searchMentionUsers).toHaveBeenLastCalledWith(
            '/admin/posts/1/discussion',
            'mi',
            expect.any(AbortSignal),
        );
        await user.keyboard('{ArrowDown}{ArrowUp}{Enter}');
        await waitFor(() => expect((box as HTMLTextAreaElement).value).toBe('Ask @Minh Nguyen '));
        expect(document.activeElement).toBe(box);
        await user.keyboard('{Control>}{Enter}{/Control}');
        await waitFor(() =>
            expect(send).toHaveBeenCalledWith('Ask @Minh Nguyen', [2], [{ id: 2, name: 'Minh Nguyen' }]),
        );
    });

    it('closes the list on Escape, keeps the text, and leaves Enter to the text box', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => h(Composer, { send }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.click(box);
        await user.keyboard('@mi');
        await screen.findByRole('option', { name: 'Minh Nguyen' });
        await user.keyboard('{Escape}');
        await waitFor(() => expect(screen.queryByRole('option', { name: 'Minh Nguyen' })).toBeNull());
        await user.keyboard('a');
        expect((box as HTMLTextAreaElement).value).toBe('@mia');
        expect(screen.queryByRole('option')).toBeNull();
        expect(send).not.toHaveBeenCalled();
    });

    it('says when nobody who can see the discussion matches', async () => {
        const user = userEvent.setup();
        await render(() => h(Composer, { send: vi.fn(async () => true) }));
        await user.click(screen.getByRole('textbox', { name: 'Message' }));
        await user.keyboard('@zz');
        expect(await screen.findByText('No match among people who can see this')).toBeTruthy();
    });
});
