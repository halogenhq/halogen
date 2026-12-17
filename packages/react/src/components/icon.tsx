import { iconNode, type IconAlias, type Icon as IconName } from '@halogenhq/core';
import { registeredIcon, type IconNode } from '@halogenhq/core/registry';
import { Icon as NodeIcon, type LucideIcon, type LucideIconNode, type LucideProps } from 'lucide-react';
import { BrowserSuspense, Loading } from '@/components/suspense';
import { useIsHydrated } from '@/hooks/use-hydrated';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// Draws a name that no response carried the drawing of, such as one that only a host's component gives, and loads on
// first use, since it brings the map of every icon to its chunk.
const DynamicIcon = lazyExport(() => import('lucide-react/dynamic'), 'DynamicIcon');

// Starts the name of an icon of the host's asset module.
const CUSTOM = 'custom:';

// Sized like the icon by the same styles.
function Placeholder() {
    return <svg aria-hidden="true" width={24} height={24} />;
}

// React names an SVG attribute that a drawing writes as SVG does, such as `fill-rule`, in camel case.
const camelCase = (name: string) => name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase());

// React's children each need a key, which lucide's published drawings leave out.
function keyed(node: IconNode) {
    return node.map(([tag, attributes], key) => {
        const props = Object.fromEntries(
            Object.entries(attributes).map(([name, value]) => [camelCase(name), value] as const),
        );
        return [tag, { ...props, key }] as LucideIconNode;
    });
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

// An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own, with its
// place empty when no asset module registers it.
export function Icon({ name, ...props }: LucideProps & { name: IconName }) {
    const node = iconNode(name);
    if (name.startsWith(CUSTOM)) {
        if (node) return <NodeIcon iconNode={keyed(node)} aria-hidden="true" {...props} />;
        return <HostIcon name={name.slice(CUSTOM.length)} {...props} />;
    }
    // Lucide takes the name for the class that its own components have.
    if (node) return <NodeIcon icon={{ name, node: keyed(node) }} {...props} />;
    return (
        <BrowserSuspense fallback={<Placeholder />}>
            <DynamicIcon
                name={name as Exclude<IconName, `custom:${string}`>}
                fallback={LoadingPlaceholder}
                {...props}
            />
        </BrowserSuspense>
    );
}

// The server runs no asset module, so the browser draws its icons.
function HostIcon({ name, ...props }: LucideProps & { name: string }) {
    const node = useIsHydrated() ? registeredIcon(name) : undefined;
    return node ? <NodeIcon iconNode={keyed(node)} aria-hidden="true" {...props} /> : <Placeholder />;
}

// The icon that the panel's `icons` gives the place, or `fallback`.
export function AliasedIcon({
    alias,
    fallback: Fallback,
    ...props
}: LucideProps & { alias: IconAlias; fallback: LucideIcon }) {
    const icon = usePanel()?.icons?.[alias];
    return icon ? <Icon {...props} name={icon} /> : <Fallback {...props} />;
}
