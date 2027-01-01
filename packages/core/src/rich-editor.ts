/** @module @internal */

// `@halogenhq/core/rich-editor`: what a rich editor's document holds, how its tools act on it and how its value reads,
// which a renderer binds to TipTap's adapter for its framework. Only the editor imports it, so it is an entry of its own,
// with TipTap, which the panel's shell leaves out.
export { captionImage } from './rich-editor-captions';
export {
    documentKey,
    holdPlace,
    holds,
    imageSource,
    placeBlock,
    toContent,
    toValue,
    type Collaborating,
    type CollaborationTarget,
} from './rich-editor-content';
export {
    CustomBlock,
    editorExtensions,
    loadEditorExtensions,
    type BlockEdit,
    type CustomBlockOptions,
    type EditorSettings,
} from './rich-editor-extensions';
export { editorAdapter, editorTriggers } from './rich-editor-mentions';
export {
    ALT_TEXT_PROMPT,
    LINK_PROMPT,
    RICH_TEXT_TOOLS,
    colorLabel,
    floatingAnchor,
    floatingNode,
    floatingOptions,
    floatingToolbars,
    groupKey,
    insertMergeTag,
    isToolGroup,
    itemKey,
    nodeLabel,
    toolStates,
    toolsOf,
    visibleGroups,
    type EditorPrompt,
    type RichTextToolStates,
} from './rich-editor-tools';
