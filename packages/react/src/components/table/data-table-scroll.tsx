import { InfiniteScroll } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useTranslator } from '@/lib/i18n';

type Props = {
    /** The props that each next page joins to those above it, which its reload asks for beside the records. */
    props: string[];
    children: ReactNode;
};

/**
 * The records of a list that scrolls infinitely: once the end of its rows or cards scrolls into view, Inertia's
 * `<InfiniteScroll>` loads the next page of `records` after its cursor, with what its records allow, and joins it to
 * the rows above, leaving the list's address as it is.
 */
export function DataTableScroll({ props, children }: Props) {
    const t = useTranslator();
    return (
        <InfiniteScroll
            data="records"
            onlyNext
            preserveUrl
            params={{ only: props }}
            className="flex flex-col gap-6"
            loading={
                <p role="status" className="py-3 text-center text-sm text-muted-foreground">
                    {t('table.pagination.loading')}
                </p>
            }
        >
            {children}
        </InfiniteScroll>
    );
}
