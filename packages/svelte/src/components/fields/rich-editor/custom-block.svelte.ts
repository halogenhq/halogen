import { CustomBlock, type CustomBlockOptions } from '@halogenhq/core/rich-editor';
import { NodeView } from '@tiptap/core';
import type { Node } from '@tiptap/pm/model';
import { mount, unmount } from 'svelte';
import BlockView from './block-view.svelte';

type Contexts = Map<unknown, unknown>;

// `NodeView` calls `mount` from its constructor, before an initializer of this class would run.
class CustomBlockNodeView extends NodeView<Contexts> {
    declare private element: HTMLElement;
    declare private show: (attrs: Node['attrs']) => void;
    declare private drawn: Record<string, unknown>;
    declare private followEditable: () => void;

    override mount() {
        const { editor, extension, node } = this;
        this.element = document.createElement('div');
        this.element.dataset.nodeViewWrapper = '';
        this.element.contentEditable = 'false';
        this.element.style.whiteSpace = 'normal';
        let attrs = $state.raw(node.attrs);
        let editable = $state(editor.isEditable);
        this.show = (next) => (attrs = next);
        this.followEditable = () => (editable = editor.isEditable);
        editor.on('update', this.followEditable);
        editor.on('transaction', this.followEditable);
        this.drawn = mount(BlockView, {
            target: this.element,
            // What the panel gives its parts, such as the catalog.
            context: this.component,
            props: {
                options: extension.options as CustomBlockOptions,
                pos: () => this.getPos(),
                onDelete: () => this.deleteNode(),
                get attrs() {
                    return attrs;
                },
                get editable() {
                    return editable;
                },
            },
        });
    }

    override get dom() {
        return this.element;
    }

    update(node: Node) {
        if (node.type !== this.node.type) return false;
        this.node = node;
        this.show(node.attrs);
        return true;
    }

    destroy() {
        this.editor.off('update', this.followEditable);
        this.editor.off('transaction', this.followEditable);
        void unmount(this.drawn);
    }
}

export function customBlockView(contexts: Contexts) {
    return CustomBlock.extend({
        addNodeView: () => (props) => new CustomBlockNodeView(contexts, props),
    });
}
