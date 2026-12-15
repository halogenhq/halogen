import type { IconAlias, Icon as IconName } from '@halogenhq/core';
import { registeredIcon } from '@halogenhq/core/registry';
import { usePage } from '@inertiajs/react';
import { Icon as NodeIcon, type LucideIcon, type LucideIconNode, type LucideProps } from 'lucide-react';
import { Loading, Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';

// Loaded on first use, since `DynamicIcon` brings the map of every icon to its chunk.
const DynamicIcon = lazyExport(() => import('lucide-react/dynamic'), 'DynamicIcon');

// Starts the name of an icon of the host's asset module.
const CUSTOM = 'custom:';

// Sized like the icon by the same styles.
function Placeholder() {
    return <svg aria-hidden="true" width={24} height={24} />;
}

// The icon's drawing loads after its chunk, and counts as loading meanwhile.
function LoadingPlaceholder() {
    return (
        <>
            <Placeholder />
            <Loading />
        </>
    );
}

// A lucide icon loads in its own chunk, and a host's icon is drawn as lucide draws its own, with its place empty when
// no asset module registers it.
export function Icon({ name, ...props }: LucideProps & { name: IconName }) {
    if (name.startsWith(CUSTOM)) {
        const node = registeredIcon(name.slice(CUSTOM.length));
        return node ? <NodeIcon iconNode={node as LucideIconNode[]} aria-hidden="true" {...props} /> : <Placeholder />;
    }
    return (
        <Suspense fallback={<Placeholder />}>
            <DynamicIcon
                name={name as Exclude<IconName, `custom:${string}`>}
                fallback={LoadingPlaceholder}
                {...props}
            />
        </Suspense>
    );
}

// The icon that the panel's `icons` gives the place, or `fallback`.
export function AliasedIcon({
    alias,
    fallback: Fallback,
    ...props
}: LucideProps & { alias: IconAlias; fallback: LucideIcon }) {
    const icon = usePage().props.panel?.icons?.[alias];
    return icon ? <Icon {...props} name={icon} /> : <Fallback {...props} />;
}
