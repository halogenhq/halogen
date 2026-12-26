// @vitest-environment jsdom
import type { Component, FormSnapshot, FormStore } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useLayoutEffect } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { WizardActions } from '@/components/layouts/wizard-actions';
import { useFormStore } from '@/hooks/use-form-store';
import { toast } from '@/lib/toast';

vi.mock('@/lib/toast', () => ({ toast: vi.fn() }));

const text = (name: string, label: string) => ({ component: 'TextInput', name, label, required: false });

const tabs = [
    {
        component: 'Tabs',
        children: [
            { component: 'Tab', key: 'profile', label: 'Profile', children: [text('name', 'Name')] },
            {
                component: 'Tab',
                key: 'recovery',
                label: 'Recovery',
                children: [text('recovery_code', 'Recovery code'), text('hint', 'Hint')],
            },
        ],
    },
] as Component[];

const wizard = [
    {
        component: 'Wizard',
        children: [
            { component: 'Step', key: 'post', label: 'Post', children: [text('post_id', 'Post')] },
            { component: 'Step', key: 'comment', label: 'Comment', children: [text('body', 'Body')] },
        ],
    },
] as Component[];

type Overrides = Partial<Pick<FormStore, 'validate'> & Pick<FormSnapshot, 'errors' | 'processing' | 'validating'>>;

const form: { store?: FormStore } = {};

// The same object until the form changes, as `FormStore` says.
function snapshotWith(store: FormStore, waiting: Partial<FormSnapshot>) {
    let last: { from: FormSnapshot; form: FormSnapshot } | undefined;
    return () => {
        const from = store.getSnapshot();
        if (last?.from !== from) last = { from, form: { ...from, ...waiting } };
        return last.form;
    };
}

// `overrides` stand in for the server: the errors that the page came with, and what the store waits for.
function Form({ schema, overrides }: { schema: Component[]; overrides: Overrides }) {
    const { errors, validate, ...waiting } = overrides;
    const opened = useFormStore({ components: schema, operation: 'create', errors });
    useLayoutEffect(() => {
        form.store = opened;
    });
    const store: FormStore = { ...opened, ...(validate && { validate }), getSnapshot: snapshotWith(opened, waiting) };
    return (
        <WizardActions value={{ submit: (label) => <button type="submit">{label ?? 'Create'}</button>, cancel: null }}>
            <form>
                <FormRenderer store={store} resourceUrl="/admin/comments" />
            </form>
        </WizardActions>
    );
}

let replace: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    window.history.replaceState(null, '', '/');
});

describe('TabsLayout', () => {
    it('opens a tab, which the URL then names, and keeps every tab mounted', async () => {
        render(<Form schema={tabs} overrides={{}} />);
        expect((await screen.findByRole('tab', { name: 'Profile' })).getAttribute('aria-selected')).toBe('true');
        // The panel's one tab style: a bar under the selected tab rather than a segmented fill.
        expect(screen.getByRole('tablist').getAttribute('data-variant')).toBe('line');
        expect(screen.getByLabelText('Recovery code').closest('[hidden]')).not.toBeNull();

        fireEvent.click(screen.getByRole('tab', { name: 'Recovery' }));
        expect(screen.getByLabelText('Recovery code').closest('[hidden]')).toBeNull();
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/?tab=recovery', preserveState: true }));
    });

    it('opens a tab at once, and writes its URL beside a reload but after a save', async () => {
        render(<Form schema={tabs} overrides={{}} />);
        const recovery = await screen.findByRole('tab', { name: 'Recovery' });
        const reload = { detail: { visit: { method: 'get', async: true, only: ['navigationBadges'] } } };
        const detail = { visit: { method: 'patch' } };
        fireEvent(document, new CustomEvent('inertia:start', reload));
        fireEvent(document, new CustomEvent('inertia:start', { detail }));
        try {
            fireEvent.click(recovery);
            expect(recovery.getAttribute('aria-selected')).toBe('true');
            expect(replace).not.toHaveBeenCalled();
        } finally {
            fireEvent(document, new CustomEvent('inertia:finish', { detail }));
        }
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/?tab=recovery', preserveState: true }));
        fireEvent(document, new CustomEvent('inertia:finish', reload));
    });

    it('opens the tab that the URL names', async () => {
        window.history.replaceState(null, '', '/?tab=recovery');
        render(<Form schema={tabs} overrides={{}} />);
        expect((await screen.findByRole('tab', { name: 'Recovery' })).getAttribute('aria-selected')).toBe('true');
        expect(replace).not.toHaveBeenCalled();
    });

    it('marks an inactive tab whose fields have errors with their count, named apart from its label', async () => {
        render(<Form schema={tabs} overrides={{ errors: { recovery_code: 'Too long.', hint: 'Too short.' } }} />);
        const recovery = await screen.findByRole('tab', { name: 'Recovery, 2 errors' });
        expect(recovery.getAttribute('aria-selected')).toBe('false');
        expect(recovery.textContent).toBe('Recovery2');
        expect(within(recovery).getByText('2').parentElement!.dataset.halogenColor).toBe('danger');
        expect(screen.getByRole('tab', { name: 'Profile' }).textContent).toBe('Profile');
    });

    it("opens the tab of the first control that fails the browser's validation", async () => {
        render(<Form schema={tabs} overrides={{}} />);
        fireEvent(await screen.findByLabelText('Hint'), new Event('invalid', { bubbles: false }));
        expect(screen.getByRole('tab', { name: 'Recovery' }).getAttribute('aria-selected')).toBe('true');
    });

    it('opens every tab around the first field that a save refused, and focuses it', async () => {
        const outer = [
            {
                component: 'Tabs',
                activeTab: 'summary',
                children: [
                    { component: 'Tab', key: 'summary', label: 'Summary', children: [text('title', 'Title')] },
                    { component: 'Tab', key: 'account', label: 'Account', children: tabs },
                ],
            },
        ] as Component[];
        const { rerender } = render(<Form schema={outer} overrides={{ processing: true }} />);
        const hint = await screen.findByLabelText('Hint');
        act(() => form.store!.setErrors({ hint: 'Too short.' }));
        rerender(<Form schema={outer} overrides={{ processing: false }} />);
        await vi.waitFor(() => expect(document.activeElement).toBe(hint));
        for (const name of ['Account, 1 error', 'Recovery, 1 error']) {
            expect(screen.getByRole('tab', { name }).getAttribute('aria-selected')).toBe('true');
        }
    });

    it("follows WAI-ARIA's tabs pattern, with every tab's panel and keys", async () => {
        render(<Form schema={tabs} overrides={{}} />);
        const tablist = await screen.findByRole('tablist');
        await act(async () => {
            await checkPattern(tablist.parentElement!, 'tabs');
        });
    });

    it('keeps the first tab open while the browser reports the later invalid controls', async () => {
        render(<Form schema={tabs} overrides={{}} />);
        fireEvent(await screen.findByLabelText('Name'), new Event('invalid', { bubbles: false }));
        // The browser runs microtasks between its reports of one validation.
        await Promise.resolve();
        fireEvent(screen.getByLabelText('Hint'), new Event('invalid', { bubbles: false }));
        expect(screen.getByRole('tab', { name: 'Profile' }).getAttribute('aria-selected')).toBe('true');
    });

    it('lists vertical tabs as vertical, which ArrowDown and ArrowUp move between', async () => {
        render(<Form schema={[{ ...tabs[0], vertical: true } as Component]} overrides={{}} />);
        expect((await screen.findByRole('tablist')).getAttribute('aria-orientation')).toBe('vertical');
        expect(screen.getByRole('tablist').className.split(' ')).not.toContain('tab-row');
        const profile = screen.getByRole('tab', { name: 'Profile' });
        const recovery = screen.getByRole('tab', { name: 'Recovery' });
        act(() => profile.focus());
        fireEvent.keyDown(profile, { key: 'ArrowDown' });
        expect(document.activeElement).toBe(recovery);
        fireEvent.keyDown(recovery, { key: 'ArrowRight' });
        expect(document.activeElement).toBe(recovery);
        fireEvent.keyDown(recovery, { key: 'ArrowUp' });
        expect(document.activeElement).toBe(profile);
    });

    it('lists vertical tabs in a horizontal strip below the md breakpoint', async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(700);
        render(<Form schema={[{ ...tabs[0], vertical: true } as Component]} overrides={{}} />);
        expect((await screen.findByRole('tablist')).getAttribute('aria-orientation')).not.toBe('vertical');
        // A row's first label starts at the card's padding, where the fields under it do.
        const profile = screen.getByRole('tab', { name: 'Profile' });
        act(() => profile.focus());
        fireEvent.keyDown(profile, { key: 'ArrowRight' });
        expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'Recovery' }));
    });

    it('opens its active tab, and shows a badge or the count of a relationship field beside a label', async () => {
        const [profile, recovery] = (tabs[0] as { children: Component[] }).children;
        const schema = [
            {
                component: 'Tabs',
                activeTab: 'recovery',
                children: [
                    { ...profile, badge: 'New', badgeColor: 'success' },
                    { ...recovery, badgeCount: 'beats' },
                ],
            },
            { component: 'Hidden', name: 'beats', default: [1, 2, 3] },
        ] as Component[];
        render(<Form schema={schema} overrides={{}} />);
        expect(await screen.findByRole('tab', { name: 'Profile New' })).not.toBeNull();
        expect(screen.getByRole('tab', { name: 'Recovery 3' }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByText('New').parentElement!.dataset.halogenColor).toBe('success');
        expect(screen.getByText('3').parentElement!.dataset.halogenColor).toBe('gray');
    });

    it('leaves out a tab whose every field its conditions hide', async () => {
        const [profile, recovery] = (tabs[0] as { children: Component[] }).children;
        const schema = [
            {
                component: 'Tabs',
                children: [profile, { ...recovery, visibleWhen: { op: 'filled', field: 'name' } }],
            },
        ] as Component[];
        render(<Form schema={schema} overrides={{}} />);
        expect(screen.queryByRole('tab', { name: 'Recovery' })).toBeNull();
        fireEvent.change(await screen.findByLabelText('Name'), { target: { value: 'Ada' } });
        expect(screen.getByRole('tab', { name: 'Recovery' })).not.toBeNull();
    });
});

describe('WizardLayout', () => {
    it("opens the next step once the server finds the step's fields valid, and submits on the last", async () => {
        const validate = vi.fn<FormStore['validate']>();
        render(<Form schema={wizard} overrides={{ validate }} />);
        expect(screen.queryByLabelText('Body')).toBeNull();
        expect(screen.queryByRole('button', { name: 'Create' })).toBeNull();

        fireEvent.click(await screen.findByRole('button', { name: 'Next' }));
        expect(validate).toHaveBeenCalledTimes(1);
        expect(validate.mock.calls[0][0]).toEqual(['post_id']);
        expect(screen.queryByLabelText('Body')).toBeNull();

        act(() => validate.mock.calls[0][1]());
        expect(screen.getByLabelText('Body')).not.toBeNull();
        expect(screen.queryByLabelText('Post')).toBeNull();
        expect(screen.getByRole('button', { name: 'Create' }).getAttribute('type')).toBe('submit');
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/?step=comment' }));

        fireEvent.click(screen.getByRole('button', { name: 'Back' }));
        expect(screen.getByRole('textbox', { name: 'Post' })).not.toBeNull();
        const steps = within(screen.getByRole('navigation', { name: 'Steps' }));
        fireEvent.click(steps.getByRole('button', { name: /Comment/ }));
        expect(screen.getByLabelText('Body')).not.toBeNull();
    });

    it.each([
        [390, true],
        [1280, false],
    ])('puts its main button first, in the bar of a phone (%i px)', async (width, docked) => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(width);
        const schema = [{ ...wizard[0], startStep: 'comment' }] as Component[];
        render(<Form schema={schema} overrides={{}} />);
        const back = await screen.findByRole('button', { name: 'Back' });
        const create = screen.getByRole('button', { name: 'Create' });
        expect(!!create.closest('[data-sticky-action-bar]')).toBe(docked);
        expect(create.compareDocumentPosition(back) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    });

    it('gives the focus to the step that opens once the button that opened it leaves', async () => {
        const validate = vi.fn<FormStore['validate']>();
        render(<Form schema={wizard} overrides={{ validate }} />);
        const next = await screen.findByRole('button', { name: 'Next' });
        next.focus();
        fireEvent.click(next);
        act(() => validate.mock.calls[0][1]());
        expect(document.activeElement).toBe(screen.getByRole('group', { name: 'Comment' }));
        const back = screen.getByRole('button', { name: 'Back' });
        back.focus();
        fireEvent.click(back);
        expect(document.activeElement).toBe(screen.getByRole('group', { name: 'Post' }));
    });

    it("shows the server's refusal of a step's validation, such as a locked record's 409, and stays (B2)", async () => {
        vi.spyOn(globalThis, 'fetch').mockResolvedValue(
            new Response(JSON.stringify({ message: 'A sent issue is locked.' }), {
                status: 409,
                headers: { 'Content-Type': 'application/json', Precognition: 'true' },
            }),
        );
        function Edit() {
            const store = useFormStore({
                components: wizard,
                operation: 'edit',
                record: { post_id: '1', body: 'Hi' },
                endpoint: { method: 'patch', url: '/x' },
            });
            return (
                <WizardActions value={{ submit: () => <button type="submit">Save</button>, cancel: null }}>
                    <form>
                        <FormRenderer store={store} resourceUrl="/admin/issues" />
                    </form>
                </WizardActions>
            );
        }
        render(<Edit />);
        await act(async () => fireEvent.click(await screen.findByRole('button', { name: 'Next' })));
        await vi.waitFor(() =>
            expect(toast).toHaveBeenCalledWith({ status: 'danger', title: 'A sent issue is locked.' }),
        );
        expect(screen.getByRole('textbox', { name: 'Post' })).not.toBeNull();
    });

    it('keeps its row of steps in place when a step shows errors (B10)', async () => {
        render(<Form schema={wizard} overrides={{ validate: vi.fn(), errors: { body: 'Required.' } }} />);
        const steps = await screen.findByRole('navigation', { name: 'Steps' });
        const row = steps.querySelector('ol')!;
        expect(row.className).toContain('items-start');
        expect(row.className).not.toContain('items-center');
        // Each connector stays at the middle of the step marks, whatever a step shows under its label.
        for (const connector of row.querySelectorAll('li[aria-hidden]')) expect(connector.className).toContain('mt-4');
    });

    it("reaches a step that the user hasn't reached from the arrow keys, and doesn't open it", async () => {
        render(<Form schema={wizard} overrides={{ validate: vi.fn() }} />);
        const steps = within(await screen.findByRole('navigation', { name: 'Steps' }));
        const post = steps.getByRole('button', { name: /Post/ });
        const comment = steps.getByRole('button', { name: /Comment/ });
        expect(post.getAttribute('aria-current')).toBe('step');
        expect(comment.getAttribute('aria-disabled')).toBe('true');
        expect(comment).toHaveProperty('disabled', false);
        expect(post.hasAttribute('aria-disabled')).toBe(false);
        expect([post.tabIndex, comment.tabIndex], 'the row is one tab stop').toEqual([0, -1]);

        post.focus();
        fireEvent.keyDown(post, { key: 'ArrowRight', code: 'ArrowRight' });
        expect(document.activeElement).toBe(comment);
        fireEvent.click(comment);
        expect(screen.queryByLabelText('Body')).toBeNull();
        fireEvent.keyDown(comment, { key: 'Home', code: 'Home' });
        expect(document.activeElement).toBe(post);
    });

    it("moves the focus to the step's first invalid field when its check fails (UX-010)", async () => {
        const validate = vi.fn<FormStore['validate']>();
        const { rerender } = render(<Form schema={wizard} overrides={{ validate }} />);
        const next = await screen.findByRole('button', { name: 'Next' });
        next.focus();
        fireEvent.click(next);
        rerender(<Form schema={wizard} overrides={{ validate, validating: true }} />);
        expect(document.activeElement).toBe(next);
        act(() => form.store!.setErrors({ post_id: 'Required.' }));
        rerender(<Form schema={wizard} overrides={{ validate, validating: false }} />);
        const post = screen.getByRole('textbox', { name: 'Post' });
        await vi.waitFor(() => expect(document.activeElement).toBe(post));
    });

    it("leaves the focus alone when a field's own check fails, with no Next pressed", async () => {
        const validate = vi.fn<FormStore['validate']>();
        const { rerender } = render(<Form schema={wizard} overrides={{ validate }} />);
        const next = await screen.findByRole('button', { name: 'Next' });
        next.focus();
        rerender(<Form schema={wizard} overrides={{ validate, validating: true }} />);
        act(() => form.store!.setErrors({ post_id: 'Required.' }));
        rerender(<Form schema={wizard} overrides={{ validate, validating: false }} />);
        expect(document.activeElement).toBe(next);
    });

    it('opens the first step with errors when a save fails on other steps only', async () => {
        window.history.replaceState(null, '', '/?step=comment');
        const { rerender } = render(<Form schema={wizard} overrides={{ processing: true }} />);
        expect(await screen.findByLabelText('Body')).not.toBeNull();
        act(() => form.store!.setErrors({ post_id: 'Required.' }));
        rerender(<Form schema={wizard} overrides={{ processing: false }} />);
        expect(screen.getByRole('textbox', { name: 'Post' })).not.toBeNull();
        expect(screen.getByRole('navigation', { name: 'Steps' }).textContent).toContain('1 error');
    });

    it('starts on its start step, says which step of how many is open, and names its submit button', async () => {
        render(
            <Form
                schema={[{ ...wizard[0], startStep: 'comment', submitLabel: 'Post it' } as Component]}
                overrides={{}}
            />,
        );
        expect(await screen.findByLabelText('Body')).not.toBeNull();
        expect(screen.getByRole('navigation', { name: 'Steps' }).textContent).toContain('Step 2 of 2');
        expect(screen.getByRole('button', { name: 'Post it' }).getAttribute('type')).toBe('submit');
    });

    it('opens any step from the row on the pages where it is skippable', async () => {
        render(
            <Form
                schema={[{ ...wizard[0], skippableOn: ['create'] } as Component]}
                overrides={{ validate: vi.fn() }}
            />,
        );
        const steps = within(await screen.findByRole('navigation', { name: 'Steps' }));
        fireEvent.click(steps.getByRole('button', { name: /Comment/ }));
        expect(screen.getByLabelText('Body')).not.toBeNull();
    });

    it('shows every step under one another on the View page', async () => {
        function View() {
            const store = useFormStore({ components: wizard, operation: 'view', record: { post_id: '1', body: 'Hi' } });
            return <FormRenderer store={store} resourceUrl="/admin/comments" />;
        }
        render(<View />);
        expect(screen.queryByRole('navigation', { name: 'Steps' })).toBeNull();
        expect(await screen.findByRole('region', { name: 'Post' })).not.toBeNull();
        // Each step heads its part as a section does, so the page keeps one heading scale.
        expect(await screen.findByRole('group', { name: 'Post' })).not.toBeNull();
        expect(screen.getByRole('group', { name: 'Body' })).not.toBeNull();
    });
});

describe('CalloutView', () => {
    const callout = (extra = {}) =>
        [{ component: 'Callout', heading: 'Gift order', ...extra }] as unknown as Component[];

    it("keeps its control actions' height when its heading alone is shorter", () => {
        const copy = { name: 'copy-number', label: 'Copy number', requiresConfirmation: false };
        render(<Form schema={callout({ controlActions: [copy] })} overrides={{}} />);
        expect(screen.getByRole('note').className).toContain('min-h-11');
        cleanup();
        render(<Form schema={callout()} overrides={{}} />);
        expect(screen.getByRole('note').className).not.toContain('min-h-11');
    });
});

describe('TableOfContents', () => {
    // Each section's top on screen, which the page's scroll moves; the sticky bars end at its top here.
    async function contentsOf(headings: string[]) {
        const sections = headings.map((heading, index) => ({
            component: 'Section',
            heading,
            children: [text(`note_${index}`, `${heading} note`)],
        })) as Component[];
        function Page() {
            const store = useFormStore({ components: sections, operation: 'create' });
            return <FormRenderer store={store} resourceUrl="/admin/posts" tableOfContents fillsPage />;
        }
        render(<Page />);
        const contents = within(await screen.findByRole('navigation', { name: 'Contents' }));
        const tops = new Map<string, number>();
        const place = async (top: (id: string, index: number) => number) => {
            for (const [index, link] of contents.getAllByRole('link').entries()) {
                const id = decodeURIComponent(link.getAttribute('href')!.slice(1));
                tops.set(id, top(id, index));
                document.getElementById(id)!.getBoundingClientRect = () => ({ top: tops.get(id)! }) as DOMRect;
            }
            await act(async () => {
                fireEvent.scroll(window);
                await new Promise((resolve) => requestAnimationFrame(resolve));
            });
        };
        await place((_, index) => 150 + index * 800);
        return {
            current: (name: string | RegExp) => contents.getByRole('link', { name }).getAttribute('aria-current'),
            // The section `to` reaches the bars, and `from` has scrolled past them.
            scroll: (from: string, to: string) =>
                place((id) => (id === to ? 0 : id === from ? -800 : (tops.get(id) ?? 0) - 800)),
        };
    }

    it('marks the section in view as the current location as the page scrolls (U6)', async () => {
        const { current, scroll } = await contentsOf(['Story', 'Publishing']);
        expect(current('Story')).toBe('location');
        expect(current('Publishing')).toBeNull();

        await scroll('section-story', 'section-publishing');
        expect(current('Publishing')).toBe('location');
        expect(current('Story')).toBeNull();
    });

    it('marks a section whose heading breaks over two lines', async () => {
        const { current, scroll } = await contentsOf(['Story', 'Billing\naddress']);
        await scroll('section-story', 'section-billing-address');
        expect(current(/Billing\s+address/)).toBe('location');
        expect(current('Story')).toBeNull();
    });
});
