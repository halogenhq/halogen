import type { Color, EmptyState, IconPrime, ImagePrime, TextPrime, UnorderedList } from '@halogenhq/core';
import { cn } from 'cn';
import { Icon } from '@/components/icon';

/** The color of a prime's text or icon: the muted text's unless it sets one. */
const textColors: Record<Color, string> = {
    primary: 'text-primary-text',
    gray: 'text-gray-text',
    success: 'text-success-text',
    warning: 'text-warning-text',
    danger: 'text-danger-text',
    info: 'text-info-text',
};

/** A placeholder for something that has nothing to show yet: its icon, heading and description, centered. */
export function EmptyStateView({ component }: { component: EmptyState }) {
    return (
        <div className="flex flex-col items-center gap-2 rounded-lg border border-dashed px-4 py-8 text-center">
            {component.icon && (
                <div className="mb-1 flex size-10 items-center justify-center rounded-full bg-muted text-muted-foreground">
                    <Icon name={component.icon} aria-hidden="true" className="size-5" />
                </div>
            )}
            <p className="text-sm font-medium">{component.heading}</p>
            {component.description && <p className="max-w-sm text-sm text-muted-foreground">{component.description}</p>}
        </div>
    );
}

/** A line of text, in the muted text's color unless it sets one. */
export function TextView({ component }: { component: TextPrime }) {
    return (
        <p className={cn('text-sm', component.color ? textColors[component.color] : 'text-muted-foreground')}>
            {component.content}
        </p>
    );
}

/** An icon, which screen readers name by its label, and pass over without one. */
export function IconView({ component }: { component: IconPrime }) {
    const color = component.color ? textColors[component.color] : 'text-muted-foreground';
    const icon = <Icon name={component.icon} aria-hidden="true" className={cn('size-5', color)} />;
    if (!component.label) return icon;
    return (
        <span role="img" aria-label={component.label} title={component.label} className="inline-flex">
            {icon}
        </span>
    );
}

/** An image at its size, or filling its column, which screen readers pass over when it is decorative. */
export function ImageView({ component }: { component: ImagePrime }) {
    return (
        <img
            src={component.url}
            alt={component.alt ?? ''}
            width={component.imageWidth ?? undefined}
            height={component.imageHeight ?? undefined}
            loading="lazy"
            className={cn(
                'max-w-full rounded-md',
                !component.imageHeight && 'h-auto',
                !component.imageWidth && 'w-full',
            )}
        />
    );
}

/** A bulleted list of lines. */
export function UnorderedListView({ component }: { component: UnorderedList }) {
    return (
        <ul className="list-disc ps-5 text-sm marker:text-muted-foreground">
            {component.items.map((item, index) => (
                <li key={index}>{item}</li>
            ))}
        </ul>
    );
}
