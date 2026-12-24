import {
    colorClass,
    type Color,
    type EmptyState,
    type IconPrime,
    type ImagePrime,
    type TextPrime,
    type UnorderedList,
} from '@halogenhq/core';
import { Icon } from '@/components/icon';
import { EmptyState as EmptyStatePattern } from '@/components/patterns/empty-state';
import { NameTip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';

// The muted text's unless the prime sets one.
function textColor(color: Color | null | undefined): string {
    return color ? colorClass(color, 'text') : 'text-muted-foreground';
}

// Dashed, since the form's own content surrounds the place that it holds.
export function EmptyStateView({ component }: { component: EmptyState }) {
    return (
        <EmptyStatePattern
            icon={component.icon && <Icon name={component.icon} />}
            title={component.heading}
            // A heading of the page or of its section names the place.
            titleAs="p"
            description={component.description}
            className="rounded-lg border border-dashed"
        />
    );
}

export function TextView({ component }: { component: TextPrime }) {
    return <p className={cn('text-sm', textColor(component.color))}>{component.content}</p>;
}

// Screen readers name it by its label, and pass over one without.
export function IconView({ component }: { component: IconPrime }) {
    const color = textColor(component.color);
    const icon = <Icon name={component.icon} aria-hidden="true" className={cn('size-5', color)} />;
    if (!component.label) return icon;
    return (
        <NameTip name={component.label} render={<span role="img" className="inline-flex" />}>
            {icon}
        </NameTip>
    );
}

// Screen readers pass over a decorative one.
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
                // A height alone gives the width by the image's proportions, which a narrow place keeps too.
                component.imageHeight ? 'object-contain' : 'h-auto',
                !component.imageWidth && (component.imageHeight ? 'w-auto' : 'w-full'),
            )}
        />
    );
}

export function UnorderedListView({ component }: { component: UnorderedList }) {
    return (
        <ul className="list-disc ps-5 text-sm marker:text-muted-foreground">
            {component.items.map((item, index) => (
                <li key={index}>{item}</li>
            ))}
        </ul>
    );
}
