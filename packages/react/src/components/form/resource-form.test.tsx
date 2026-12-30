// @vitest-environment jsdom
import type { Component, Resource } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ResourceForm } from '@/components/form/resource-form';

const renders = vi.hoisted(() => ({ form: 0 }));

vi.mock('@/components/form/form-renderer', async (original) => {
    const actual = await original<typeof import('@/components/form/form-renderer')>();
    return {
        ...actual,
        FormRenderer: (props: Parameters<typeof actual.FormRenderer>[0]) => {
            renders.form++;
            return actual.FormRenderer(props);
        },
    };
});

afterEach(cleanup);

const text = (name: string, label: string) => ({ component: 'TextInput', name, label, required: true });

const issues = {
    slug: 'issues',
    modelLabel: 'issue',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { columns: {}, components: [text('title', 'Title')] },
    table: {},
} as unknown as Resource;

describe('ResourceForm', () => {
    it.each([
        ["one card in the card's footer", [text('title', 'Title')], true],
        [
            'several cards under them',
            [text('title', 'Title'), { component: 'Section', heading: 'Cover', children: [text('line', 'Line')] }],
            false,
        ],
    ])('keeps the buttons at the end of %s, once the resource takes them off the window', (_, components, inCard) => {
        const resource = { ...issues, form: { columns: {}, components: components as Component[] } };
        render(<ResourceForm resource={resource} />);
        const button = screen.getByRole('button', { name: 'Create' });
        expect(!!button.closest('[data-slot="card-footer"]')).toBe(inCard);
        expect(button.closest('[data-sticky-action-bar]')).toBeNull();
    });

    it('draws its form again for the letter that leaves it unsaved, and for none after it', () => {
        render(<ResourceForm resource={issues} record={{ id: 1, title: 'Spring' }} />);
        const title = screen.getByRole('textbox', { name: 'Title' });
        const type = (value: string) => {
            renders.form = 0;
            fireEvent.change(title, { target: { value } });
            return renders.form;
        };
        expect(type('Spring i')).toBe(1);
        expect(type('Spring is')).toBe(0);
        expect(type('Spring iss')).toBe(0);
        expect((title as HTMLInputElement).value).toBe('Spring iss');
    });
});
