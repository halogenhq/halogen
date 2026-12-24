// @vitest-environment jsdom
import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { afterEach, describe, expect, it } from 'vitest';
import { editorAdapter } from './rich-editor-mentions';

describe('the Trigger Menu adapter of a TipTap editor', () => {
    let editor: Editor | undefined;
    afterEach(() => editor?.destroy());

    it('reads no caret and no element from an editor whose view is not mounted', () => {
        editor = new Editor({ element: null, extensions: [StarterKit], content: '<p>Hello</p>' });
        const adapter = editorAdapter(editor);

        expect(adapter.selection()).toBeNull();
        expect(adapter.element).toBeUndefined();
    });

    it('subscribes before the view mounts and hears its composition once it does', () => {
        editor = new Editor({ element: null, extensions: [StarterKit], content: '<p>Hello</p>' });
        const changes: string[] = [];
        const unsubscribe = editorAdapter(editor).subscribe((change) => changes.push(change.type));

        editor.mount(document.createElement('div'));
        editor.view.dom.dispatchEvent(new CompositionEvent('compositionstart'));
        unsubscribe();
        editor.view.dom.dispatchEvent(new CompositionEvent('compositionend'));

        expect(changes).toEqual(['compositionstart']);
    });
});
