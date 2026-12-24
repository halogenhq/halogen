import { isBlankText, trim, type DiscussionUser } from '@halogenhq/core';
import { mentionedKeys, searchMentionUsers } from '@halogenhq/core/discussions';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import {
    textFieldAdapter,
    TriggerMenu,
    type TextEditorAdapter,
    type TriggerDefinition,
} from '@ui-sdk/react/trigger-menu';
import { ArrowUpIcon } from 'lucide-react';
import { useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';

// `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
// sends. The box keeps the focus once the message is sent.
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
        <form onSubmit={submit}>
            <InputGroup>
                <TriggerMenu
                    editor={editor}
                    triggers={triggers}
                    onSelect={(value) => {
                        const user = found.current.get(value);
                        if (user) setPicked((users) => [...users, user]);
                    }}
                >
                    <InputGroupTextarea
                        ref={(element) => {
                            box.current = element;
                            if (element && editor?.element !== element) setEditor(textFieldAdapter(element));
                        }}
                        value={value}
                        aria-label={label}
                        placeholder={placeholder}
                        autoFocus={autoFocus}
                        rows={2}
                        className="max-h-48 min-h-12"
                        onChange={(event) => onChange(event.target.value)}
                        onKeyDown={keyDown}
                    />
                    <MentionList label={t('discussions.mentions.label')} empty={t('discussions.mentions.empty')} />
                </TriggerMenu>
                <InputGroupAddon align="block-end" className="justify-end">
                    {onCancel && (
                        <InputGroupButton size="sm" onClick={onCancel}>
                            {t('discussions.composer.cancel')}
                        </InputGroupButton>
                    )}
                    <InputGroupButton
                        type="submit"
                        variant="default"
                        size="icon-sm"
                        // The registry fades the whole group around a button that is disabled by its native attribute.
                        className="data-disabled:opacity-50"
                        aria-label={submitLabel}
                        disabled={sending || isBlankText(value)}
                        focusableWhenDisabled
                    >
                        <ArrowUpIcon aria-hidden="true" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </form>
    );
}
