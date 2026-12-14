import { router } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { formDraftKey, isSecret, rememberDraft, restoreDraft } from './remember';
import type { FieldComponent } from './components';
import type { Component, FieldBase } from './contract.gen';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(
    name: string,
    component: FieldComponent['component'],
    props: Partial<FieldComponent> = {},
): FieldComponent {
    return { ...base, ...props, name, component } as FieldComponent;
}

/** The history entry's remembered state, which `router.remember` writes and `router.restore` reads. */
function rememberInMemory() {
    const state = new Map<string, unknown>();
    vi.spyOn(router, 'remember').mockImplementation((data, key = 'default') => void state.set(key, data));
    vi.spyOn(router, 'restore').mockImplementation((key = 'default') => state.get(key) as never);
    return state;
}

afterEach(() => vi.restoreAllMocks());

describe('formDraftKey', () => {
    it("names the record's key, or a new record", () => {
        expect(formDraftKey('posts', '7')).toBe('halogen:posts:7');
        expect(formDraftKey('posts')).toBe('halogen:posts:new');
    });
});

describe('isSecret', () => {
    it.each([
        ['a password', field('password', 'TextInput', { type: 'password' }), true],
        ['a file', field('cover', 'FileUpload'), true],
        [
            'a repeater with a file',
            field('gallery', 'Repeater', { children: [field('image', 'FileUpload')] as Component[] }),
            true,
        ],
        [
            'a builder with a password in a block',
            field('blocks', 'Builder', {
                blocks: [
                    { name: 'login', label: 'Login', children: [field('secret', 'TextInput', { type: 'password' })] },
                ],
            } as Partial<FieldComponent>),
            true,
        ],
        ['a text', field('title', 'TextInput'), false],
        ['an email', field('email', 'TextInput', { type: 'email' }), false],
        [
            'a repeater of texts',
            field('links', 'Repeater', { children: [field('url', 'TextInput')] as Component[] }),
            false,
        ],
    ])('%s: %s', (_, component, secret) => {
        expect(isSecret(component)).toBe(secret);
    });
});

describe('rememberDraft and restoreDraft', () => {
    const fields = [
        field('name', 'TextInput'),
        field('password', 'TextInput', { type: 'password' }),
        field('avatar', 'FileUpload'),
    ];
    const values = { name: 'Ada', password: 'hunter2', avatar: 'upload-token' };

    it('remembers the values without the secrets', () => {
        const state = rememberInMemory();
        rememberDraft('halogen:staff:1', fields, values, '2026-12-01T10:00:00Z');
        expect(state.get('halogen:staff:1')).toEqual({ version: '2026-12-01T10:00:00Z', values: { name: 'Ada' } });
        expect(restoreDraft('halogen:staff:1', '2026-12-01T10:00:00Z')).toEqual({ name: 'Ada' });
    });

    it('drops a draft of a record that changed since', () => {
        rememberInMemory();
        rememberDraft('halogen:staff:1', fields, values, '2026-12-01T10:00:00Z');
        expect(restoreDraft('halogen:staff:1', '2026-12-02T09:00:00Z')).toBeUndefined();
    });

    it("restores a new record's draft, which has no version", () => {
        rememberInMemory();
        rememberDraft('halogen:staff:new', fields, values, undefined);
        expect(restoreDraft('halogen:staff:new', undefined)).toEqual({ name: 'Ada' });
    });

    it('forgets a draft', () => {
        rememberInMemory();
        rememberDraft('halogen:staff:1', fields, values, 3);
        rememberDraft('halogen:staff:1', fields, null, 3);
        expect(restoreDraft('halogen:staff:1', 3)).toBeUndefined();
    });
});
