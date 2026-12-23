import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { SearchIcon, XIcon } from 'lucide-react';
import { useRef, type ComponentProps } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { Input } from '@/components/ui/input';
import { Kbd } from '@/components/ui/kbd';
import { useKeyBindings, useSingleKeyShortcuts } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const KEYS = '/';

type Props = Pick<ComponentProps<typeof Input>, 'onBlur' | 'onKeyDown' | 'placeholder'> & {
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
    const [singleKeys] = useSingleKeyShortcuts();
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
        <div className="relative min-w-0 flex-1 basis-40 @md/list:max-w-sm">
            <AliasedIcon
                alias="tablesSearchField"
                fallback={SearchIcon}
                className="pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
            />
            <Input
                {...input}
                ref={field}
                value={value}
                onValueChange={onValueChange}
                onKeyDown={(event) => {
                    if (event.key !== 'Escape' || value === '') return onKeyDown?.(event);
                    event.preventDefault();
                    event.stopPropagation();
                    onClear();
                }}
                aria-label={t('table.search')}
                aria-keyshortcuts={showsKey ? hint.ariaKeyshortcuts : undefined}
                maxLength={1000}
                className={cn(
                    'h-control ps-8 text-ellipsis',
                    value !== '' ? 'pe-8' : showsKey && 'pointer-fine:pe-9',
                    fieldSurface,
                )}
            />
            {value !== '' ? (
                <Button
                    variant="ghost"
                    iconOnly
                    size="xs"
                    className="absolute end-1 top-1/2 hit-area -translate-y-1/2 text-muted-foreground"
                    aria-label={t('table.clear_search')}
                    onClick={() => {
                        onClear();
                        field.current?.focus();
                    }}
                >
                    <XIcon aria-hidden="true" />
                </Button>
            ) : (
                showsKey && (
                    <Kbd
                        aria-hidden="true"
                        className="absolute end-1.5 top-1/2 hidden -translate-y-1/2 pointer-fine:inline-flex"
                    >
                        {hint.text}
                    </Kbd>
                )
            )}
        </div>
    );
}
