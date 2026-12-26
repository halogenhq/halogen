// @vitest-environment jsdom
import { fireEvent, screen, waitFor } from '@testing-library/dom';
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { options, topicsField } from './fixtures';

type Tag = { id?: number; name: string };

beforeAll(() => import('../src/spatie-tags-input.js'));

afterEach(() => document.body.replaceChildren());

function field(value: Tag[]) {
    const changes: Tag[][] = [];
    const element = Object.assign(document.createElement('spatie-tags-input'), {
        ...topicsField,
        value,
        options,
        controlId: 'topics',
    });
    element.addEventListener('halogen-change', (event) => changes.push((event as CustomEvent<Tag[]>).detail));
    document.body.append(element);
    return { input: screen.getByRole('combobox'), changes };
}

describe('the tags field', () => {
    it('leaves a disabled field its tags alone', () => {
        const { input } = field([{ id: 1, name: 'Rust' }]);
        expect(input).toHaveProperty('placeholder', 'New tag');
        Object.assign(document.querySelector('spatie-tags-input')!, { disabled: true });
        expect(input).toHaveProperty('placeholder', '');
        expect(screen.getByText('Rust')).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
    });
    it('suggests the tags that the search finds and the typed name as a new tag, and adds the one chosen by its ID', async () => {
        const { input, changes } = field([{ id: 2, name: 'WebAssembly' }]);
        fireEvent.input(input, { target: { value: 'rust' } });
        const suggestions = await screen.findAllByRole('option');
        expect(suggestions.map((option) => option.textContent)).toEqual(['Rust', 'Rust embedded']);

        fireEvent.input(input, { target: { value: 'Rust e' } });
        await waitFor(() =>
            expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
                'Rust embedded',
                'Create “Rust e”',
            ]),
        );
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(changes).toEqual([[{ id: 2, name: 'WebAssembly' }, { id: 3, name: 'Rust embedded' }]]);
        expect(screen.queryAllByRole('option')).toEqual([]);
    });

    it('says that no tag matches, and adds the typed name as a new tag', async () => {
        const { input, changes } = field([]);
        fireEvent.input(input, { target: { value: 'Zig' } });
        await screen.findByText('No tags match.');
        expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual(['Create “Zig”']);
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(changes).toEqual([[{ name: 'Zig' }]]);
    });

    it('takes a tag off with its button, and the last one with Backspace', () => {
        const { input, changes } = field([
            { id: 1, name: 'Rust' },
            { id: 2, name: 'WebAssembly' },
        ]);
        fireEvent.click(screen.getByRole('button', { name: 'Remove Rust' }));
        expect(changes).toEqual([[{ id: 2, name: 'WebAssembly' }]]);
        fireEvent.keyDown(input, { key: 'Backspace' });
        expect(changes.at(-1)).toEqual([]);
    });
});
