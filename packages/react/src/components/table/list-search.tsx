import { isComposing } from '@ui-sdk/core';
import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { SearchIcon, XIcon } from 'lucide-react';
import { useRef, type ComponentProps } from 'react';
import { AliasedIcon } from '@/components/icon';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { Kbd } from '@/components/ui/kbd';
import { useKeyBindings, useSingleKeyShortcuts } from '@/hooks/use-key-bindings';
import { useTranslator } from '@/lib/i18n';

const KEYS = '/';

type Props = Pick<ComponentProps<typeof InputGroupInput>, 'onBlur' | 'onKeyDown' | 'placeholder'> & {
    value: string;
    onValueChange: (value: string) => void;
    onClear: () => void;
    // One list of the page, never a table that another page embeds, which it may have several of.
    hasShortcut: boolean;
};

// Escape clears the search, and leaves an empty one's key to what the list sits in, such as a dialog.
export function ListSearch({ value, onValueChange, onClear, hasShortcut, onKeyDown, ...input }: Props) {
    const t = useTranslator();
    const field = useRef<HTMLInputElement>(null);
    const hint = useShortcutHint(KEYS);
    const singleKeys = useSingleKeyShortcuts();
    useKeyBindings(
        hasShortcut
            ? [
                  {
                      id: 'halogen:list-search',
                      label: t('table.search_list'),
                      keys: KEYS,
                      run: () => field.current?.focus(),
                  },
              ]
            : [],
    );
    const showsKey = hasShortcut && singleKeys;
    return (
        <InputGroup className="min-w-0 flex-1 basis-40 @max-3xs/list:basis-full group-data-with-actions/toolbar:@max-xs/list:basis-full group-data-inline-chips/toolbar:w-70 group-data-inline-chips/toolbar:flex-initial group-data-inline-chips/toolbar:basis-auto @md/list:max-w-sm">
            <InputGroupInput
                {...input}
                ref={field}
                value={value}
                onValueChange={onValueChange}
                onKeyDown={(event) => {
                    if (isComposing(event)) return;
                    if (event.key !== 'Escape' || value === '') return onKeyDown?.(event);
                    event.preventDefault();
                    event.stopPropagation();
                    onClear();
                }}
                aria-label={t('table.search')}
                aria-keyshortcuts={showsKey ? hint.ariaKeyshortcuts : undefined}
                maxLength={1000}
                className="text-ellipsis"
            />
            <InputGroupAddon className="@max-xs/list:hidden">
                <AliasedIcon alias="tablesSearchField" fallback={SearchIcon} aria-hidden="true" />
            </InputGroupAddon>
            {value !== '' ? (
                <InputGroupAddon align="inline-end">
                    <InputGroupButton
                        size="icon-xs"
                        aria-label={t('table.clear_search')}
                        onClick={() => {
                            onClear();
                            field.current?.focus();
                        }}
                    >
                        <XIcon aria-hidden="true" />
                    </InputGroupButton>
                </InputGroupAddon>
            ) : (
                showsKey && (
                    <InputGroupAddon align="inline-end" className="hidden pointer-fine:flex">
                        <Kbd aria-hidden="true">{hint.text}</Kbd>
                    </InputGroupAddon>
                )
            )}
        </InputGroup>
    );
}
