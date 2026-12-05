import { usePage } from '@inertiajs/react';
import type { LucideIcon, LucideProps } from 'lucide-react';
import { lazy, Suspense } from 'react';
import { registeredIcon } from '@/lib/registry';
import type { IconAlias, Icon as IconName, SharedData } from '@/types';

// Loaded on first use, since `DynamicIcon` brings the map of every icon to its chunk.
const DynamicIcon = lazy(() => import('lucide-react/dynamic').then((module) => ({ default: module.DynamicIcon })));

/** What the name of an icon of the host's asset module starts with (`Icon::custom`). */
const CUSTOM = 'custom:';

/** Holds the icon's place while its chunk loads, sized like the icon by the same styles. */
function Placeholder() {
    return <svg aria-hidden="true" width={24} height={24} />;
}

/**
 * An icon by the name the schema gives: a lucide icon, loaded in its own chunk the first time a page shows it, or one
 * that the host's asset module registers (`registerHalogenIcon`), whose place stays empty when none does.
 */
export function Icon({ name, ...props }: LucideProps & { name: IconName }) {
    if (name.startsWith(CUSTOM)) {
        const Custom = registeredIcon(name.slice(CUSTOM.length));
        return Custom ? <Custom aria-hidden="true" {...props} /> : <Placeholder />;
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
    const icon = usePage<SharedData>().props.panel?.icons?.[alias];
    return icon ? <Icon {...props} name={icon} /> : <Fallback {...props} />;
}
