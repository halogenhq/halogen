import { describeMissing, registeredElement } from '@halogenhq/core/registry';
import { type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { HostElement } from '@/components/host-element';
import { useIsHydrated } from '@/hooks/use-hydrated';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { hostComponent } from '@/lib/registry';

type Props<P> = {
    // The name that the host's asset module registers the component under.
    name: string;
    props: P;
    fallback?: ReactNode;
};

// A component (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset
// module registers it or its code fails to load. The server runs no asset module, so the browser draws all of them, and
// the server's page holds `fallback` in their place.
export function HostComponent<P extends object>({ name, props, fallback = null }: Props<P>) {
    if (!useIsHydrated()) return fallback;
    if (registeredElement(name)) {
        return (
            <Suspense fallback={fallback}>
                <HostElement name={name} props={props} />
            </Suspense>
        );
    }
    const Component = hostComponent<P>(name, () => <UnknownComponent name={name} isBroken />);
    if (!Component) return <UnknownComponent name={name} />;
    return (
        <Suspense fallback={fallback}>
            {/* oxlint-disable-next-line react/static-components -- the registry keeps one component per name */}
            <Component {...props} />
        </Suspense>
    );
}

// `isBroken` means that the component's own code failed to load (see `describeMissing`).
export function UnknownComponent({ name, isBroken = false }: { name: string; isBroken?: boolean }) {
    const panel = usePanel();
    const t = useTranslator();
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            <p>
                {t('forms.unknown_component')} <code className="font-mono text-foreground">{name}</code>
            </p>
            <p>{describeMissing(t, name, panel?.assetModules ?? [], isBroken)}</p>
        </div>
    );
}
