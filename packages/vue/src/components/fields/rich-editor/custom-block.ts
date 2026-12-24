import { CustomBlock } from '@halogenhq/core/rich-editor';
import { VueNodeViewRenderer } from '@tiptap/vue-3';
import BlockView from './block-view.vue';

export const CustomBlockView = CustomBlock.extend({
    addNodeView: () => VueNodeViewRenderer(BlockView),
});
