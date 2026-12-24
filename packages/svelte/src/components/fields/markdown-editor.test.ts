// @vitest-environment jsdom
import type { MarkdownEditor } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { setPlatform } from '@ui-sdk/core/testing';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import { MarkdownEditorField, markdownEdit } from '@/components/fields/markdown-editor';
import { base, controlled } from '@/test/fields';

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
        part(MarkdownEditorField, {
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
    const notes = {
        ...base,
        name: 'notes',
        label: 'Notes',
        nullable: true,
        toolbarButtons: [['bold', 'link'], ['heading', 'table'], ['undo']] as MarkdownEditor['toolbarButtons'],
    } satisfies MarkdownEditor;

    it('writes the Markdown as typed, wraps the selection from the toolbar, and clears to null', async () => {
        const { onChange } = controlled('', (props) => part(MarkdownEditorField, { component: notes, ...props }));
        const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
        expect(screen.getByRole('toolbar', { name: 'Formatting of Notes' })).toBeTruthy();
        await fireEvent.input(textarea, 'Hello world');
        expect(onChange).toHaveBeenLastCalledWith('Hello world');
        textarea.setSelectionRange(6, 11);
        await fireEvent.click(screen.getByRole('button', { name: 'Bold' }));
        expect(onChange).toHaveBeenLastCalledWith('Hello **world**');
        expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([8, 13]);
        await fireEvent.keyDown(textarea, { key: 'b', ctrlKey: true });
        expect(onChange).toHaveBeenLastCalledWith('Hello world');
        await fireEvent.input(textarea, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it("shows a button's name and shortcut in a tooltip as the keyboard reaches it", async () => {
        controlled('', (props) => part(MarkdownEditorField, { component: notes, ...props }));
        const bold = screen.getByRole('button', { name: 'Bold' });
        expect(bold.getAttribute('aria-keyshortcuts')).toBe('Control+B');
        await fireEvent.keyDown(document.body, { key: 'Tab' });
        await act(() => bold.focus());
        const tooltip = await screen.findByRole('tooltip');
        expect(tooltip.textContent).toContain('Bold');
        expect(tooltip.querySelector('kbd')?.textContent).toContain('Ctrl+B');
    });

    it('attaches an uploaded image as Markdown with its token, which the preview shows from the file', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        URL.createObjectURL = vi.fn(() => 'blob:shot');
        const end = vi.fn();
        const attaching = {
            ...notes,
            toolbarButtons: [['bold', 'attachFiles']],
            fileAttachmentsAcceptedFileTypes: ['image/png'],
        } satisfies MarkdownEditor;
        const { onChange } = controlled('Look', (props) =>
            part(MarkdownEditorField, {
                component: attaching,
                target: { resource: 'comments' },
                trackUpload: () => end,
                ...props,
            }),
        );
        const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
        textarea.setSelectionRange(4, 4);
        await fireEvent.click(screen.getByRole('button', { name: 'Attach images' }));
        const input = document.querySelector<HTMLInputElement>('input[type=file]')!;
        expect(input.accept).toBe('image/png');
        await fireEvent.change(input, { target: { files: [new File(['png'], 'shot.png', { type: 'image/png' })] } });
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('Look\n![shot.png](tok)\n'));
        const sent = new URL((request.mock.calls[0][0] as { url: string }).url, 'https://forge.test');
        expect([sent.searchParams.get('resource'), sent.searchParams.get('field')]).toEqual(['comments', 'notes']);
        expect(end).toHaveBeenCalledTimes(1);
        await fireEvent.click(screen.getByRole('tab', { name: 'Preview' }));
        expect((await screen.findByRole('img', { name: 'shot.png' })).getAttribute('src')).toBe('blob:shot');
    });

    it('attaches nothing without a target', () => {
        const attaching = { ...notes, toolbarButtons: [['bold', 'attachFiles']] } satisfies MarkdownEditor;
        controlled('', (props) => part(MarkdownEditorField, { component: attaching, ...props }));
        expect(screen.queryByRole('button', { name: 'Attach images' })).toBeNull();
    });

    it('previews the Markdown sanitized', async () => {
        controlled('# Plan\n\n<img src=x onerror="alert(1)"> **bold**', (props) =>
            part(MarkdownEditorField, { component: notes, ...props }),
        );
        await fireEvent.click(screen.getByRole('tab', { name: 'Preview' }));
        const heading = await screen.findByRole('heading', { name: 'Plan' });
        const preview = heading.parentElement!;
        expect(preview.querySelector('strong')?.textContent).toBe('bold');
        expect(preview.querySelector('img')?.hasAttribute('onerror')).toBe(false);
    });

    it('edits the lines a block covers, and toggles a block off', () => {
        expect(markdownEdit('one\ntwo', 1, 5, 'orderedList')).toMatchObject({
            from: 0,
            to: 7,
            insert: '1. one\n2. two',
        });
        expect(markdownEdit('- one\n- two', 0, 11, 'bulletList')).toMatchObject({ insert: 'one\ntwo' });
        expect(markdownEdit('Title', 2, 2, 'heading')).toMatchObject({ insert: '## Title', select: [8, 8] });
        expect(markdownEdit('see', 0, 3, 'link')).toMatchObject({ insert: '[see]()', select: [6, 6] });
        expect(markdownEdit('a', 1, 1, 'codeBlock')).toMatchObject({ from: 0, to: 1, insert: '```\na\n```' });
        expect(markdownEdit('Intro', 5, 5, 'table').insert).toBe('\n\n|  |  |\n| --- | --- |\n|  |  |\n');
    });
});
