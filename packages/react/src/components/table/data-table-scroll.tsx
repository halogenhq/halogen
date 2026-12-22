import { InfiniteScroll } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useTranslator } from '@/lib/i18n';

type Props = {
    // Each next page joins them to those above it, and its reload asks for them beside the records.
    props: string[];
    children: ReactNode;
};

// Leaves the list's address as it is.
export function DataTableScroll({ props, children }: Props) {
    const t = useTranslator();
    return (
        // One child of the page, whose gaps the component's markers beside the records would each take.
        <div>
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
        </div>
    );
}
