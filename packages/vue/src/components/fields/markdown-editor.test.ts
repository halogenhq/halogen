// @vitest-environment jsdom
import type { MarkdownEditor } from '@halogenhq/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { MarkdownEditorField as BareMarkdownEditorField } from '@/components/fields/markdown-editor';
import { base, controlled, framed } from '@/test/fields';

const MarkdownEditorField = framed(BareMarkdownEditorField);

afterEach(() => {
    cleanup();
    setPlatform('other');
});

const shortcutNotes = {
    name: 'notes',
    label: 'Notes',
    required: false,
    nullable: true,
    toolbarButtons: [['bold', 'link']],
} as MarkdownEditor;

it("types in the registry's Textarea and runs a tool's shortcut on the platform's modifier (U13)", async () => {
    setPlatform('apple');
    const onChange = vi.fn();
    draw(() =>
        h(MarkdownEditorField, {
            component: shortcutNotes,
            value: 'Hello world',
            onChange,
            id: 'notes',
            disabled: false,
        }),
    );
    const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
    expect(textarea.dataset.slot).toBe('input-group-control');
    textarea.setSelectionRange(6, 11);
    await fireEvent.keyDown(textarea, { key: 'b', ctrlKey: true });
    expect(onChange).not.toHaveBeenCalled();
    await fireEvent.keyDown(textarea, { key: 'b', metaKey: true });
    expect(onChange).toHaveBeenLastCalledWith('Hello **world**');
});

describe('MarkdownEditorField', () => {
    it('attaches nothing without a target', () => {
        const attaching = { ...base, toolbarButtons: [['bold', 'attachFiles']] } satisfies MarkdownEditor;
        controlled('', (props) => h(MarkdownEditorField, { component: attaching, ...props }));
        expect(screen.queryByRole('button', { name: 'Attach images' })).toBeNull();
    });
});
