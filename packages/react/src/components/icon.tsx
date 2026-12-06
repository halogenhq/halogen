import type { IconAlias, Icon as IconName } from '@halogenhq/core';
import { registeredIcon } from '@halogenhq/core/registry';
import { usePage } from '@inertiajs/react';
import { Icon as NodeIcon, type LucideIcon, type LucideIconNode, type LucideProps } from 'lucide-react';
import { lazy, Suspense } from 'react';

// Loaded on first use, since `DynamicIcon` brings the map of every icon to its chunk.
const DynamicIcon = lazy(() => import('lucide-react/dynamic').then((module) => ({ default: module.DynamicIcon })));

/** What the name of an icon of the host's asset module starts with (`Icon::custom`). */
const CUSTOM = 'custom:';

/** Holds the icon's place while its chunk loads, sized like the icon by the same styles. */
function Placeholder() {
    return <svg aria-hidden="true" width={24} height={24} />;
}

/**
 * An icon by the name the schema gives: a lucide icon, loaded in its own chunk the first time a page shows it, or the
 * icon node that the host's asset module registers (`registerHalogenIcon`), drawn as lucide draws its own, whose place
 * stays empty when none does.
 */
export function Icon({ name, ...props }: LucideProps & { name: IconName }) {
    if (name.startsWith(CUSTOM)) {
        const node = registeredIcon(name.slice(CUSTOM.length));
        return node ? <NodeIcon iconNode={node as LucideIconNode[]} aria-hidden="true" {...props} /> : <Placeholder />;
    }
    return (
        <Suspense fallback={<Placeholder />}>
            <DynamicIcon name={name as Exclude<IconName, `custom:${string}`>} fallback={Placeholder} {...props} />
        </Suspense>
    );
}

/** The icon of a place where the panel shows one of its own: the one that `Panel::icons` gives it, or `fallback`. */
export function AliasedIcon({
    alias,
    fallback: Fallback,
    ...props
}: LucideProps & { alias: IconAlias; fallback: LucideIcon }) {
    const icon = usePage().props.panel?.icons?.[alias];
    return icon ? <Icon {...props} name={icon} /> : <Fallback {...props} />;
}
