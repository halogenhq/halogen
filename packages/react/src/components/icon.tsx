import { iconNode, reportUndrawnIcon, type IconAlias, type Icon as IconName } from '@halogenhq/core';
import { registeredIcon, type IconNode } from '@halogenhq/core/registry';
import { Icon as NodeIcon, type LucideIcon, type LucideIconNode, type LucideProps } from 'lucide-react';
import { useEffect, type ReactNode } from 'react';
import { useIsHydrated } from '@/hooks/use-hydrated';
import { usePanel } from '@/lib/panel-context';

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

// An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own. A name
// without a drawing shows `missing`, or keeps the icon's place empty and is reported.
export function Icon({ name, missing, ...props }: LucideProps & { name: IconName; missing?: ReactNode }) {
    const node = iconNode(name);
    if (name.startsWith(CUSTOM)) {
        if (node) return <NodeIcon iconNode={keyed(node)} aria-hidden="true" {...props} />;
        return <HostIcon name={name} missing={missing} {...props} />;
    }
    // Lucide takes the name for the class that its own components have.
    if (node) return <NodeIcon icon={{ name, node: keyed(node) }} {...props} />;
    return missing === undefined ? <UndrawnIcon name={name} /> : missing;
}

// The server runs no asset module, so the browser draws its icons.
function HostIcon({ name, missing, ...props }: LucideProps & { name: string; missing?: ReactNode }) {
    const isHydrated = useIsHydrated();
    if (!isHydrated) return missing === undefined ? <Placeholder /> : missing;
    const node = registeredIcon(name.slice(CUSTOM.length));
    if (node) return <NodeIcon iconNode={keyed(node)} aria-hidden="true" {...props} />;
    return missing === undefined ? <UndrawnIcon name={name} /> : missing;
}

function UndrawnIcon({ name }: { name: string }) {
    useEffect(() => reportUndrawnIcon(name), [name]);
    return <Placeholder />;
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
