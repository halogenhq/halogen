// @vitest-environment jsdom
import { EditorView } from '@codemirror/view';
import { screen } from '@testing-library/svelte';

import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import BareCodeEditorField from '@/components/fields/code-editor.svelte';
import { base, controlled, framed } from '@/test/fields';

const CodeEditorField = framed(BareCodeEditorField);

afterEach(cleanup);

describe('CodeEditorField', () => {
    const editor = { ...base, label: 'Structured data', language: 'json' as const };

    it('shows the text, writes what is typed, and follows a value written elsewhere', async () => {
        const { onChange, set } = controlled('{"a": 1}', (props) =>
            part(CodeEditorField, { component: editor, ...props }),
        );
        const content = screen.getByRole('textbox', { name: 'Structured data' });
        expect(content.id).toBe('title');
        expect(content.textContent).toBe('{"a": 1}');
        const view = EditorView.findFromDOM(content)!;
        await act(() => view.dispatch({ changes: { from: view.state.doc.length, insert: '\n' } }));
        expect(onChange).toHaveBeenLastCalledWith('{"a": 1}\n');
        await set('[]');
        expect(view.state.doc.toString()).toBe('[]');
    });

    it("writes null for a nullable column's empty editor, and edits nothing when read-only", async () => {
        const { onChange } = controlled('x', (props) =>
            part(CodeEditorField, { component: { ...editor, nullable: true }, ...props }),
        );
        const view = EditorView.findFromDOM(screen.getByRole('textbox', { name: 'Structured data' }))!;
        await act(() => view.dispatch({ changes: { from: 0, to: 1 } }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        cleanup();
        controlled('x', (props) => part(CodeEditorField, { component: { ...editor, readOnly: true }, ...props }));
        const content = screen.getByRole('textbox', { name: 'Structured data' });
        expect(content.getAttribute('contenteditable')).toBe('false');
        expect(content.getAttribute('aria-readonly')).toBe('true');
    });
});
