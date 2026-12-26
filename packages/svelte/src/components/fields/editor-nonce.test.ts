// @vitest-environment jsdom
import { waitFor } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import BareCodeEditorField from '@/components/fields/code-editor.svelte';
import { RichEditorField as BareRichEditorField } from '@/components/fields/rich-editor';
import { base, controlled, framed } from '@/test/fields';
import { part } from '@/test/parts';

const RichEditorField = framed(BareRichEditorField);
const CodeEditorField = framed(BareCodeEditorField);

vi.mock('@halogenhq/core', async (original) => ({
    ...(await original<typeof import('@halogenhq/core')>()),
    cspNonce: 'abc',
}));

// The panel's policy blocks a style that a library writes without it.
it("gives the stylesheets of the code and the rich text editors the page's nonce", async () => {
    const editor = { ...base, toolbarButtons: [], fileAttachmentsAcceptedFileTypes: [] };
    controlled('{}', (props) => part(CodeEditorField, { component: { ...base, language: 'json' }, ...props }));
    controlled('<p>Hello</p>', (props) => part(RichEditorField, { component: editor, ...props }));
    const nonces = (text: string) =>
        [...document.querySelectorAll('style')]
            .filter((style) => style.textContent.includes(text))
            .map((style) => style.getAttribute('nonce'));
    await waitFor(() => expect(nonces('.ProseMirror')).toEqual(['abc']));
    expect(nonces('.cm-')).toEqual(['abc']);
});
