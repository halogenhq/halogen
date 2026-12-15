import type { Action, Component } from '@halogenhq/core';
import { afterEach, expect, it, vi } from 'vitest';
import { chunks as modals, startAction } from '@/components/actions/action-chunks';
import { chunks as controls } from '@/components/form/form-chunks';

afterEach(() => {
    vi.restoreAllMocks();
});

// The chunks that `action` starts, by their maps' names.
function starts(action: Partial<Action>) {
    const started: string[] = [];
    for (const map of [modals, controls] as Record<string, () => Promise<unknown>>[]) {
        for (const name of Object.keys(map)) {
            vi.spyOn(map, name).mockImplementation(async () => started.push(name));
        }
    }
    startAction({ name: 'publish', label: 'Publish', requiresConfirmation: false, ...action });
    return started;
}

const select = { component: 'Select', name: 'author', label: 'Author' } as Component;

it('starts the modal that the action opens, with the controls of its fields', () => {
    expect(starts({ requiresConfirmation: true })).toEqual(['confirmation']);
    expect(starts({ recordModal: true })).toEqual(['confirmation']);
    expect(starts({ requiresConfirmation: true, schema: [select] })).toEqual(['form', 'Select']);
    expect(starts({ inModal: true })).toEqual(['view']);
});

it('starts the dialog of the built-in import and export', () => {
    expect(starts({ name: 'import' })).toEqual(['import']);
    expect(starts({ name: 'export' })).toEqual(['export']);
});

it('starts nothing for an action that runs at once', () => {
    expect(starts({})).toEqual([]);
});
