import { Fragment, type ReactNode } from 'react';
import {
    TriggerMenuContent,
    TriggerMenuEmpty,
    TriggerMenuItem,
    TriggerMenuList,
    TriggerMenuSeparator,
    TriggerMenuStatus,
    type TriggerMenuDataItem,
} from '@ui-sdk/react/trigger-menu';
import { useTranslator } from '@/lib/i18n';

// The suggestions of a Trigger Menu, such as the users an `@` mentions: a polite status that says how many match or
// that they load, in the panel's language, and the list at the caret, in the top layer, drawn as the registry draws a
// menu. The menu above it holds the triggers and the editor.
// `apart` is an item that is no user: it comes first, with its icon and a line under it.
export function MentionList({
    label,
    empty,
    apart,
}: {
    label: string;
    empty: string;
    apart?: { value: string; icon: ReactNode };
}) {
    const t = useTranslator();
    const loading = t('controls.pending');
    return (
        <>
            <TriggerMenuStatus className="sr-only">
                {(state) =>
                    state.loading ? loading : state.count > 0 ? t('controls.results', { count: state.count }) : ''
                }
            </TriggerMenuStatus>
            <TriggerMenuContent
                align="start"
                sideOffset={4}
                className="max-h-(--available-height) min-w-48 overflow-y-auto rounded-lg bg-popover p-1 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-none"
            >
                <TriggerMenuEmpty className="px-1.5 py-1 text-muted-foreground">
                    {(state) => (state.empty ? (state.loading ? loading : empty) : null)}
                </TriggerMenuEmpty>
                <TriggerMenuList aria-label={label} className="aria-busy:opacity-60">
                    {(state) =>
                        (state.items as TriggerMenuDataItem[]).map((item, at, { length }) => {
                            const isApart = item.value === apart?.value;
                            return (
                                <Fragment key={item.value}>
                                    <TriggerMenuItem
                                        value={item.value}
                                        label={item.label}
                                        className="flex cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 select-none data-disabled:opacity-50 data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                                    >
                                        {isApart && apart?.icon}
                                        {item.label}
                                    </TriggerMenuItem>
                                    {isApart && at < length - 1 && (
                                        <TriggerMenuSeparator className="-mx-1 my-1 h-px bg-border" />
                                    )}
                                </Fragment>
                            );
                        })
                    }
                </TriggerMenuList>
            </TriggerMenuContent>
        </>
    );
}
