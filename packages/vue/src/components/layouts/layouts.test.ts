// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { checkPattern } from '@ui-sdk/core/testing';
import { screen } from '@testing-library/vue';
import { act, cleanup, draw } from '@/test/draw';
import { afterEach, beforeEach, describe, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormStore } from '@/lib/use-form-store';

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

const Form = defineComponent(() => {
    const store = useFormStore(() => ({ components: tabs, operation: 'create' }));
    return () => h(FormRenderer, { store, resourceUrl: '/admin/comments' });
});

beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('TabsLayout', () => {
    it("follows WAI-ARIA's tabs pattern, with every tab's panel and keys", async () => {
        draw(() => h(Form));
        const tablist = await screen.findByRole('tablist');
        await act(async () => {
            await checkPattern(tablist.parentElement!, 'tabs');
        });
    });
});
