import type { ReactNode } from 'react';

type Pair = { name: string; label: string; value: ReactNode };

// Short labels beside their values, as wide as the longest label, up to half of the row.
export function Pairs({ pairs }: { pairs: Pair[] }) {
    return (
        <dl className="grid grid-cols-[fit-content(50%)_1fr] gap-x-3 gap-y-1">
            {pairs.map(({ name, label, value }) => (
                <div key={name} className="contents">
                    <dt className="wrap-anywhere text-muted-foreground">{label}</dt>
                    <dd className="min-w-0 wrap-anywhere whitespace-pre-wrap text-foreground">{value}</dd>
                </div>
            ))}
        </dl>
    );
}
