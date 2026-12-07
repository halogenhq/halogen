import type { MergeTag, SelectOption } from '@halogenhq/core';
import { searchMentions } from '@halogenhq/core/rich-content';
import Mention from '@tiptap/extension-mention';
import type { SuggestionKeyDownProps, SuggestionProps } from '@tiptap/suggestion';
import { cn } from 'cn';
import { useId, useLayoutEffect, type RefObject } from 'react';
import { useTranslator } from '@/lib/i18n';

/** An item that a suggestion offers: what the node stores as its `id`, and its label. */
export type SuggestionItem = { id: string; label: string };

/** A suggestion list that is open: its items, the one the arrow keys are on, where it shows and what picks an item. */
export type OpenSuggestion = {
    items: SuggestionItem[];
    index: number;
    anchor: DOMRect | null;
    pick: (item: SuggestionItem) => void;
};

/**
 * What the editor's suggestion lists draw through: the field's state, which the extensions open, move and close. It is
 * one object for the editor's life, so its extensions keep it while the field renders again.
 */
export type SuggestionBridge = {
    show: (suggestion: OpenSuggestion | null) => void;
    current: () => OpenSuggestion | null;
};

function render(bridge: SuggestionBridge) {
    const open = (props: SuggestionProps<SuggestionItem, SuggestionItem>, index = 0) =>
        bridge.show({
            items: props.items,
            index: Math.min(index, Math.max(props.items.length - 1, 0)),
            anchor: props.clientRect?.() ?? null,
            pick: (item) => props.command(item),
        });
    return () => ({
        onStart: (props: SuggestionProps<SuggestionItem, SuggestionItem>) => open(props),
        onUpdate: (props: SuggestionProps<SuggestionItem, SuggestionItem>) => open(props, bridge.current()?.index),
        onExit: () => bridge.show(null),
        onKeyDown: ({ event }: SuggestionKeyDownProps) => {
            const current = bridge.current();
            if (!current) return false;
            const count = current.items.length;
            if (event.key === 'Escape') {
                bridge.show(null);
                return true;
            }
            if (count === 0) return false;
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                const step = event.key === 'ArrowDown' ? 1 : count - 1;
                bridge.show({ ...current, index: (current.index + step) % count });
                return true;
            }
            if (event.key === 'Enter' || event.key === 'Tab') {
                current.pick(current.items[current.index]);
                return true;
            }
            return false;
        },
    });
}

/**
 * The editor's `@` mentions: TipTap's mention node, as `<span data-type="mention" data-id data-label>`, whose records
 * the server searches at the editor's `url`, each once no save is in flight.
 */
export function mentionExtension(url: string, bridge: SuggestionBridge) {
    return Mention.configure({
        suggestion: {
            char: '@',
            items: async ({ query }) => {
                try {
                    const options: SelectOption[] = await searchMentions(url, query);
                    return options.map((option) => ({ id: String(option.value), label: option.label }));
                } catch {
                    return [];
                }
            },
            render: render(bridge),
        },
    });
}

/**
 * The editor's merge tags, typed after `{{`: a `<span data-type="mergeTag" data-id="{name}">`, which shows its label in
 * braces, and which the application fills as it renders the content.
 */
export function mergeTagExtension(tags: MergeTag[], bridge: SuggestionBridge) {
    const label = (name: string) => tags.find((tag) => tag.name === name)?.label ?? name;
    return Mention.extend({ name: 'mergeTag' }).configure({
        renderText: ({ node }) => `{{ ${label(node.attrs.id as string)} }}`,
        renderHTML: ({ node }) => [
            'span',
            { 'data-type': 'mergeTag', 'data-id': node.attrs.id as string },
            `{{ ${label(node.attrs.id as string)} }}`,
        ],
        suggestion: {
            char: '{{',
            items: ({ query }) =>
                tags
                    .filter((tag) => `${tag.name} ${tag.label}`.toLowerCase().includes(query.trim().toLowerCase()))
                    .map((tag) => ({ id: tag.name, label: tag.label })),
            render: render(bridge),
        },
    });
}

/**
 * The open suggestion list, below the text that opened it, as a listbox that the editor's text box controls: the arrow
 * keys move through it, Enter or Tab picks, and Escape closes it.
 */
export function SuggestionList({
    suggestion,
    editorElement,
    container,
}: {
    suggestion: OpenSuggestion;
    editorElement: HTMLElement;
    container: RefObject<HTMLDivElement | null>;
}) {
    const t = useTranslator();
    const id = useId();
    const optionId = (index: number) => `${id}-${index}`;

    useLayoutEffect(() => {
        editorElement.setAttribute('aria-controls', id);
        if (suggestion.items.length > 0)
            editorElement.setAttribute('aria-activedescendant', optionId(suggestion.index));
        else editorElement.removeAttribute('aria-activedescendant');
        return () => {
            editorElement.removeAttribute('aria-controls');
            editorElement.removeAttribute('aria-activedescendant');
        };
    });

    // Below the typed text, from its start: its left edge, or its right edge in a right-to-left page.
    const frame = container.current;
    const box = frame?.getBoundingClientRect();
    const rtl = frame ? getComputedStyle(frame).direction === 'rtl' : false;
    const position =
        suggestion.anchor && box
            ? {
                  top: suggestion.anchor.bottom - box.top + 4,
                  insetInlineStart: rtl ? box.right - suggestion.anchor.right : suggestion.anchor.left - box.left,
              }
            : { top: 0, insetInlineStart: 0 };

    return (
        <div
            id={id}
            role="listbox"
            aria-label={t('forms.fields.editor.suggestions')}
            className="absolute z-20 max-h-64 min-w-48 overflow-y-auto rounded-md border border-border bg-popover p-1 text-sm text-popover-foreground shadow-md"
            style={position}
        >
            {suggestion.items.length === 0 ? (
                <p className="px-2 py-1.5 text-muted-foreground">{t('forms.fields.editor.no_suggestions')}</p>
            ) : (
                suggestion.items.map((item, index) => (
                    <div
                        key={item.id}
                        id={optionId(index)}
                        role="option"
                        aria-selected={index === suggestion.index}
                        className={cn(
                            'cursor-default rounded-sm px-2 py-1.5 text-start',
                            index === suggestion.index && 'bg-inset',
                        )}
                        onMouseDown={(event) => {
                            event.preventDefault();
                            suggestion.pick(item);
                        }}
                    >
                        {item.label}
                    </div>
                ))
            )}
        </div>
    );
}
