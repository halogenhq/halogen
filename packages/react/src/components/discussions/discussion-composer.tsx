import { isBlankText, trim, colorClass, type DiscussionUser } from '@halogenhq/core';
import { mentionedKeys, searchMentionUsers } from '@halogenhq/core/discussions';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import {
    textFieldAdapter,
    TriggerMenu,
    type TextEditorAdapter,
    type TriggerDefinition,
} from '@ui-sdk/react/trigger-menu';
import { useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

/**
 * A message's text box, whose `@` opens UI SDK's Trigger Menu of the users who may read the discussion, which the
 * server searches and narrows once typing pauses, and whose Enter with Cmd or Ctrl sends. The text stays in `value`,
 * which the caller keeps, and the box keeps the focus once the message is sent.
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
    const [editor, setEditor] = useState<TextEditorAdapter>();
    const [picked, setPicked] = useState<DiscussionUser[]>([]);
    const [sending, setSending] = useState(false);
    // The users of the last search, by key, which a chosen item's value names.
    const found = useRef(new Map<string, DiscussionUser>());

    const triggers = useMemo<TriggerDefinition[]>(
        () => [
            {
                char: '@',
                items: async (query, { signal }) => {
                    const users = await searchMentionUsers(url, query, signal);
                    for (const user of users) found.current.set(String(user.id), user);
                    return users.map((user) => ({ value: String(user.id), label: user.name }));
                },
            },
        ],
        [url],
    );

    async function submit(event?: FormEvent) {
        event?.preventDefault();
        const body = trim(value);
        if (!body || sending) return;
        setSending(true);
        try {
            if (await onSubmit(body, mentionedKeys(body, picked), picked)) setPicked([]);
        } finally {
            setSending(false);
            box.current?.focus();
        }
    }

    function keyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
        // The menu takes Enter while it's open.
        if (!event.defaultPrevented && matchesShortcut(event.nativeEvent, 'mod+enter')) {
            event.preventDefault();
            void submit();
        }
    }

    return (
        <form onSubmit={submit} className="flex flex-col gap-2">
            <TriggerMenu
                editor={editor}
                triggers={triggers}
                onSelect={(value) => {
                    const user = found.current.get(value);
                    if (user) setPicked((users) => [...users, user]);
                }}
            >
                <Textarea
                    ref={(element) => {
                        box.current = element;
                        if (element && editor?.element !== element) setEditor(textFieldAdapter(element));
                    }}
                    value={value}
                    aria-label={label}
                    placeholder={placeholder}
                    autoFocus={autoFocus}
                    rows={3}
                    className={cn('max-h-48 min-h-20 resize-none', fieldSurface)}
                    onChange={(event) => onChange(event.target.value)}
                    onKeyDown={keyDown}
                />
                <MentionList label={t('discussions.mentions.label')} empty={t('discussions.mentions.empty')} />
            </TriggerMenu>
            <div className="flex justify-end gap-2">
                {onCancel && (
                    <Button type="button" variant="ghost" size="sm" onClick={onCancel}>
                        {t('discussions.composer.cancel')}
                    </Button>
                )}
                <Button
                    type="submit"
                    size="sm"
                    className={cn('h-control-sm', colorClass('primary', 'solid'))}
                    disabled={sending || isBlankText(value)}
                >
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}
