import {
    TriggerMenuContent,
    TriggerMenuEmpty,
    TriggerMenuItem,
    TriggerMenuList,
    TriggerMenuStatus,
    type TriggerMenuDataItem,
} from '@ui-sdk/react/trigger-menu';
import { useTranslator } from '@/lib/i18n';

/**
 * The suggestions of a Trigger Menu, such as the users an `@` mentions: a polite status that says how many match or
 * that they load, in the panel's language, and the list at the caret, in the top layer, drawn as the registry draws a
 * menu. The menu above it holds the triggers and the editor.
 */
export function MentionList({ label, empty }: { label: string; empty: string }) {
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
                        (state.items as TriggerMenuDataItem[]).map((item) => (
                            <TriggerMenuItem
                                key={item.value}
                                value={item.value}
                                label={item.label}
                                className="cursor-default rounded-md px-1.5 py-1 select-none data-disabled:opacity-50 data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                            >
                                {item.label}
                            </TriggerMenuItem>
                        ))
                    }
                </TriggerMenuList>
            </TriggerMenuContent>
        </>
    );
}
