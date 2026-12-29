// @vitest-environment jsdom
import type { Component, FormSnapshot, FormStore } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { checkPattern } from '@ui-sdk/core/testing';
import { screen } from '@testing-library/vue';
import { act, cleanup, draw } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h, provide, watch } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { WizardActions } from '@/components/layouts/wizard-actions';
import { useFormStore } from '@/lib/use-form-store';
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

// `overrides` stand in for the server: the errors that the page came with, and what the store waits for.
const Form = defineComponent(
    (props: { schema: Component[]; overrides: Overrides }) => {
        const { errors, validate } = props.overrides;
        const opened = useFormStore(() => ({ components: props.schema, operation: 'create', errors }));
        form.store = opened;
        const listeners = new Set<() => void>();
        const store: FormStore = {
            ...opened,
            ...(validate && { validate }),
            subscribe: (listener) => {
                listeners.add(listener);
                const stop = opened.subscribe(listener);
                return () => {
                    listeners.delete(listener);
                    stop();
                };
            },
            getSnapshot: () => {
                const { processing, validating } = props.overrides;
                const snapshot = opened.getSnapshot();
                return {
                    ...snapshot,
                    processing: processing ?? snapshot.processing,
                    validating: validating ?? snapshot.validating,
                };
            },
        };
        watch(
            () => props.overrides,
            () => listeners.forEach((listener) => listener()),
        );
        provide(WizardActions, {
            submit: (label) => h('button', { type: 'submit' }, label ?? 'Create'),
            cancel: () => null,
        });
        return () => h('form', null, [h(FormRenderer, { store, resourceUrl: '/admin/comments' })]);
    },
    { props: ['schema', 'overrides'] },
);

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
        draw(() => h(Form, { schema: tabs, overrides: {} }));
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
        draw(() => h(Form, { schema, overrides: {} }));
        const back = await screen.findByRole('button', { name: 'Back' });
        const create = screen.getByRole('button', { name: 'Create' });
        expect(!!create.closest('[data-sticky-action-bar]')).toBe(docked);
        expect(create.compareDocumentPosition(back) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    });

    it("leaves the focus alone when a field's own check fails, with no Next pressed", async () => {
        const validate = vi.fn<FormStore['validate']>();
        const { rerender } = draw(() => h(Form, { schema: wizard, overrides: { validate } }));
        const next = await screen.findByRole('button', { name: 'Next' });
        next.focus();
        await rerender(() => h(Form, { schema: wizard, overrides: { validate, validating: true } }));
        await act(() => form.store!.setErrors({ post_id: 'Required.' }));
        await rerender(() => h(Form, { schema: wizard, overrides: { validate, validating: false } }));
        expect(document.activeElement).toBe(next);
    });
});
