import type { Selection } from '@halogenhq/core/table';
import { use, type ReactNode } from 'react';
import { ListCardContext } from '@/components/table/list-frame';
import { WithSnapshot } from '@/hooks/use-snapshot';
import type { Slot } from '@/hooks/use-slot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    selection: Selection;
    bar: Slot | undefined;
    // The page's checkbox, which a list without a selectable record leaves out.
    selectPage: ReactNode;
    // Under the page's top bar as the list scrolls, but in a dialog, whose rows scroll under its own heading.
    sticky: boolean;
    // Under a board, whose cards then stay in place as it shows, at the window's end, over a phone's bar of page actions.
    below?: boolean;
};

// Cards have no header to hold the page's checkbox and the selection's bar, so a row over them does. It shows before a
// record is selected too, so that selecting one moves no card.
export function SelectionStrip({ selection, bar, selectPage, sticky, below }: Props) {
    const t = useTranslator();
    const isBand = use(ListCardContext) && !below;
    return (
        <WithSnapshot source={selection} select={isSelecting}>
            {(selected) => {
                const selecting = !!bar && selected;
                return (
                    <div
                        data-list-selection={selecting && sticky && !below ? '' : undefined}
                        className={cn(
                            'flex h-9 min-w-0 items-center gap-2',
                            isBand && 'h-11 border-t bg-muted px-4 dark:bg-muted/50',
                            !selectPage && !selecting && 'hidden',
                            selecting &&
                                sticky &&
                                !below &&
                                cn('sticky top-(--sticky-offset) z-10', isBand ? 'dark:bg-muted' : 'bg-background'),
                            selecting &&
                                below &&
                                'sticky bottom-(--toast-offset-bottom) z-10 mx-4 h-auto rounded-xl border bg-popover p-1.5 shadow-lg',
                        )}
                    >
                        {selectPage && (
                            <label className="flex flex-none items-center gap-2 text-sm text-muted-foreground">
                                {selectPage}
                                {!selecting && t('table.selection.select_page')}
                            </label>
                        )}
                        {bar && <div ref={bar.ref} className="flex min-w-0 flex-1 empty:hidden" />}
                    </div>
                );
            }}
        </WithSnapshot>
    );
}

export const isSelecting = ({ keys, allMatching }: { keys: ReadonlySet<string>; allMatching: boolean }) =>
    allMatching || keys.size > 0;
