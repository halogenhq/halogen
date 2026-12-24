import { formatDate } from '@halogenhq/core/formatted-date';
import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

// A passkey, a token or a client that the user may take back, whose button names it.
export function CredentialRow(props: {
    className?: string;
    icon?: ReactNode;
    title: string;
    badge?: string;
    lines: string[];
    action: string;
    onAction: () => void;
}) {
    return (
        <li className={cn('flex items-start gap-3', props.className)}>
            {props.icon && (
                <span className="mt-0.5 text-muted-foreground" aria-hidden>
                    {props.icon}
                </span>
            )}
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="min-w-0 text-sm wrap-anywhere font-medium">{props.title}</span>
                    {props.badge && (
                        <Badge
                            variant="outline"
                            className="h-auto min-h-5 shrink text-start wrap-anywhere whitespace-normal"
                        >
                            {props.badge}
                        </Badge>
                    )}
                </div>
                {props.lines.map((line) => (
                    <span key={line} className="text-sm text-muted-foreground">
                        {line}
                    </span>
                ))}
            </div>
            <Button variant="ghost" onClick={props.onAction} aria-label={`${props.action} ${props.title}`}>
                {props.action}
            </Button>
        </li>
    );
}

// Formats a day in the panel's locale and time zone.
export function useDay() {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return (text: string) => formatDate(text, { format: 'date', locale, timeZone })?.text ?? text;
}
