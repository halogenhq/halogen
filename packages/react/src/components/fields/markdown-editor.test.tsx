// @vitest-environment jsdom
import type { MarkdownEditor } from '@halogenhq/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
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

it("types in the registry's Textarea and runs a tool's shortcut on the platform's modifier (U13)", () => {
    setPlatform('apple');
    const onChange = vi.fn();
    render(
        <MarkdownEditorField
            component={shortcutNotes}
            value="Hello world"
            onChange={onChange}
            id="notes"
            disabled={false}
        />,
    );
    const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
    expect(textarea.dataset.slot).toBe('input-group-control');
    textarea.setSelectionRange(6, 11);
    fireEvent.keyDown(textarea, { key: 'b', ctrlKey: true });
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.keyDown(textarea, { key: 'b', metaKey: true });
    expect(onChange).toHaveBeenLastCalledWith('Hello **world**');
});

describe('MarkdownEditorField', () => {
    it('attaches nothing without a target', () => {
        const attaching = { ...base, toolbarButtons: [['bold', 'attachFiles']] } satisfies MarkdownEditor;
        controlled('', (props) => <MarkdownEditorField component={attaching} {...props} />);
        expect(screen.queryByRole('button', { name: 'Attach images' })).toBeNull();
    });
});
