// @vitest-environment jsdom
import type { Component, FormSnapshot, FormStore } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, render, screen } from '@testing-library/react';
import { useLayoutEffect } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { WizardActions } from '@/components/layouts/wizard-actions';
import { useFormStore } from '@/hooks/use-form-store';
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

beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    window.history.replaceState(null, '', '/');
});

describe('TabsLayout', () => {
    it("follows WAI-ARIA's tabs pattern, with every tab's panel and keys", async () => {
        render(<Form schema={tabs} overrides={{}} />);
        const tablist = await screen.findByRole('tablist');
        await act(async () => {
            await checkPattern(tablist.parentElement!, 'tabs');
        });
    });
});

describe('WizardLayout', () => {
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

    it('keeps its row of steps in place when a step shows errors (B10)', async () => {
        render(<Form schema={wizard} overrides={{ validate: vi.fn(), errors: { body: 'Required.' } }} />);
        const steps = await screen.findByRole('navigation', { name: 'Steps' });
        const row = steps.querySelector('ol')!;
        expect(row.className).toContain('items-start');
        expect(row.className).not.toContain('items-center');
        // Each connector stays at the middle of the step marks, whatever a step shows under its label.
        for (const connector of row.querySelectorAll('li[aria-hidden]')) expect(connector.className).toContain('mt-4');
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
