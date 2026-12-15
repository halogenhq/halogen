import type { RichEditorBlock } from '@halogenhq/core';
import { storedBlockPreview } from '@halogenhq/core/rich-content';
import { mergeAttributes, Node } from '@tiptap/core';
import { NodeViewWrapper, ReactNodeViewRenderer, type ReactNodeViewProps } from '@tiptap/react';
import { PencilIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

/** A custom block to insert, or one of the content's to edit, at `pos`, with its config. */
export type BlockEdit = { block: RichEditorBlock; config?: Record<string, unknown>; pos?: number };

type Options = {
    /** The editor's own routes, under which the server previews its blocks. */
    url: string;
    blocks: RichEditorBlock[];
    /** Opens the block's modal. */
    edit: (edit: BlockEdit) => void;
};

/**
 * A custom block: a `<div data-type="customBlock" data-id data-config>`, as the server's sanitizer keeps it, which the
 * editor shows as the server previews it, in a frame that names it and edits or removes it.
 */
export const CustomBlock = Node.create<Options>({
    name: 'customBlock',
    group: 'block',
    atom: true,
    draggable: true,
    addOptions: () => ({ url: '', blocks: [], edit: () => {} }),
    addAttributes: () => ({
        id: {
            default: null,
            parseHTML: (element) => element.getAttribute('data-id'),
            renderHTML: (attributes) => ({ 'data-id': attributes.id }),
        },
        config: {
            default: {},
            parseHTML: (element) => {
                try {
                    return JSON.parse(element.getAttribute('data-config') ?? '{}') as unknown;
                } catch {
                    return {};
                }
            },
            renderHTML: (attributes) => ({ 'data-config': JSON.stringify(attributes.config ?? {}) }),
        },
    }),
    parseHTML: () => [{ tag: 'div[data-type="customBlock"]' }],
    renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes({ 'data-type': 'customBlock' }, HTMLAttributes)],
    addNodeView() {
        return ReactNodeViewRenderer(BlockView);
    },
});

function BlockView({ node, extension, getPos, deleteNode, editor }: ReactNodeViewProps) {
    const t = useTranslator();
    const { url, blocks, edit } = extension.options as Options;
    const id = node.attrs.id as string;
    const config = node.attrs.config as Record<string, unknown>;
    const stored = JSON.stringify(config);
    const block = blocks.find((candidate) => candidate.id === id) ?? { id, label: id };
    const [preview, setPreview] = useState<{ html?: string; failed?: boolean }>({});

    useEffect(() => {
        let current = true;
        setPreview({});
        storedBlockPreview(url, id, JSON.parse(stored) as Record<string, unknown>).then(
            (html) => current && setPreview({ html }),
            () => current && setPreview({ failed: true }),
        );
        return () => {
            current = false;
        };
    }, [url, id, stored]);

    return (
        <NodeViewWrapper
            data-drag-handle=""
            className="my-2 rounded-lg border border-input bg-background"
            contentEditable={false}
        >
            <div className="flex items-center gap-2 border-b border-input px-2 py-1 text-sm font-medium">
                {block.icon && <Icon name={block.icon} aria-hidden="true" className="size-4 text-muted-foreground" />}
                <span className="min-w-0 flex-1 truncate">{block.label}</span>
                {editor.isEditable && (
                    <>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.editor.edit_block', { label: block.label })}
                            title={t('forms.fields.editor.edit_block', { label: block.label })}
                            onClick={() => edit({ block, config, pos: getPos() })}
                        >
                            <PencilIcon aria-hidden="true" />
                        </Button>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.editor.delete_block', { label: block.label })}
                            title={t('forms.fields.editor.delete_block', { label: block.label })}
                            onClick={deleteNode}
                        >
                            <Trash2Icon aria-hidden="true" />
                        </Button>
                    </>
                )}
            </div>
            <div className="p-3">
                {preview.html !== undefined ? (
                    // The application's own HTML, which its block renders and the server answers.
                    <div dangerouslySetInnerHTML={{ __html: preview.html }} />
                ) : preview.failed ? (
                    <p role="alert" className="text-sm text-destructive">
                        {t('forms.fields.editor.block_failed')}
                    </p>
                ) : (
                    <Skeleton className="h-16 w-full" />
                )}
            </div>
        </NodeViewWrapper>
    );
}
