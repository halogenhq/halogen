import type { DiscussionUser } from '@halogenhq/core';
import { insertMention, mentionQuery, mentionedKeys, searchMentionUsers } from '@halogenhq/core/discussions';
import { cn } from 'cn';
import { useEffect, useId, useRef, useState, type FormEvent, type KeyboardEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { useTranslator } from '@/lib/i18n';

/** How long the picker waits after a keystroke before it searches. */
const SEARCH_DELAY = 200;

/**
 * A message's text box, whose `@` opens a picker of the users who may read the discussion, which the server searches
 * and narrows, and whose Enter with Cmd or Ctrl sends. The text stays in `value`, which the caller keeps, and the box
 * keeps the focus once the message is sent.
 */
export function DiscussionComposer({
    url,
    value,
    onChange,
    onSubmit,
    label,
    placeholder,
    submitLabel,
    onCancel,
    autoFocus,
}: {
    url: string;
    value: string;
    onChange: (value: string) => void;
    onSubmit: (body: string, mentions: Array<number | string>, picked: DiscussionUser[]) => Promise<boolean>;
    label: string;
    placeholder: string;
    submitLabel: string;
    onCancel?: () => void;
    autoFocus?: boolean;
}) {
    const t = useTranslator();
    const box = useRef<HTMLTextAreaElement>(null);
    const listId = useId();
    const [picked, setPicked] = useState<DiscussionUser[]>([]);
    const [query, setQuery] = useState<{ start: number; search: string } | null>(null);
    const [options, setOptions] = useState<DiscussionUser[]>([]);
    const [active, setActive] = useState(0);
    const [sending, setSending] = useState(false);

    useEffect(() => {
        if (!query) {
            setOptions([]);
            return;
        }
        const controller = new AbortController();
        const timer = setTimeout(() => {
            searchMentionUsers(url, query.search, controller.signal).then(
                (users) => {
                    setOptions(users);
                    setActive(0);
                },
                () => {},
            );
        }, SEARCH_DELAY);
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [url, query?.start, query?.search]);

    const open = query !== null;

    function track(text: string, caret: number) {
        onChange(text);
        setQuery(mentionQuery(text, caret));
    }

    function pick(user: DiscussionUser) {
        const element = box.current;
        if (!element || !query) return;
        const next = insertMention(value, query.start, element.selectionStart, user.name);
        onChange(next.text);
        setPicked((users) => [...users, user]);
        setQuery(null);
        requestAnimationFrame(() => {
            element.focus();
            element.setSelectionRange(next.caret, next.caret);
        });
    }

    async function submit(event?: FormEvent) {
        event?.preventDefault();
        const body = value.trim();
        if (!body || sending) return;
        setSending(true);
        try {
            if (await onSubmit(body, mentionedKeys(body, picked), picked)) {
                setPicked([]);
                setQuery(null);
            }
        } finally {
            setSending(false);
            box.current?.focus();
        }
    }

    function keyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
        if (open && options.length > 0) {
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                const step = event.key === 'ArrowDown' ? 1 : -1;
                setActive((index) => (index + step + options.length) % options.length);
                return;
            }
            if (event.key === 'Enter' || event.key === 'Tab') {
                event.preventDefault();
                pick(options[active]);
                return;
            }
        }
        if (open && event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            setQuery(null);
            return;
        }
        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
            event.preventDefault();
            void submit();
        }
    }

    const optionId = (index: number) => `${listId}-${index}`;
    return (
        <form onSubmit={submit} className="relative flex flex-col gap-2">
            <Textarea
                ref={box}
                value={value}
                aria-label={label}
                placeholder={placeholder}
                autoFocus={autoFocus}
                rows={3}
                className="max-h-48 min-h-20 resize-none"
                aria-controls={open ? listId : undefined}
                aria-activedescendant={open && options.length > 0 ? optionId(active) : undefined}
                onChange={(event) => track(event.target.value, event.target.selectionStart)}
                onKeyDown={keyDown}
                onBlur={() => setQuery(null)}
            />
            {open && (
                <ul
                    id={listId}
                    role="listbox"
                    aria-label={t('discussions.mentions.label')}
                    className="absolute bottom-full start-0 z-10 mb-1 max-h-56 w-full overflow-y-auto rounded-md border bg-popover p-1 text-sm shadow-md"
                >
                    {options.length === 0 ? (
                        <li
                            role="option"
                            aria-disabled
                            aria-selected={false}
                            className="px-2 py-1.5 text-muted-foreground"
                        >
                            {t('discussions.mentions.empty')}
                        </li>
                    ) : (
                        options.map((user, index) => (
                            <li
                                key={String(user.id)}
                                id={optionId(index)}
                                role="option"
                                aria-selected={index === active}
                                className={cn('cursor-default rounded-sm px-2 py-1.5', index === active && 'bg-accent')}
                                onMouseDown={(event) => {
                                    event.preventDefault();
                                    pick(user);
                                }}
                            >
                                {user.name}
                            </li>
                        ))
                    )}
                </ul>
            )}
            <div className="flex justify-end gap-2">
                {onCancel && (
                    <Button type="button" variant="ghost" size="sm" onClick={onCancel}>
                        {t('discussions.composer.cancel')}
                    </Button>
                )}
                <Button type="submit" size="sm" disabled={sending || value.trim() === ''}>
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}
