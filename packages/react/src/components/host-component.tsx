import {
    describeMissing,
    hasFailedModule,
    moduleLoading,
    registeredComponent,
    registeredElement,
    retryHostPart,
} from '@halogenhq/core/registry';
import { createContext, Fragment, use, useCallback, useState, type ReactNode } from 'react';
import { ErrorBoundary, FailedNotice } from '@/components/error-boundary';
import { Suspense } from '@/components/suspense';
import { HostElement } from '@/components/host-element';
import { useIsHydrated } from '@/hooks/use-hydrated';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { forgetFailedComponent, hostComponent } from '@/lib/registry';

type Props<P> = {
    // The name that the host's asset module registers the component under.
    name: string;
    props: P;
    fallback?: ReactNode;
};

// A component (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset
// module registers it, its code fails to load or it throws. The server runs no asset module, so the browser draws all of
// them, and the server's page holds `fallback` in their place.
export function HostComponent<P extends object>({ name, props, fallback = null }: Props<P>) {
    if (!useIsHydrated()) return fallback;
    return (
        <HostBoundary name={name}>
            <AfterModuleOf name={name} fallback={fallback}>
                <RegisteredComponent name={name} props={props} fallback={fallback} />
            </AfterModuleOf>
        </HostBoundary>
    );
}

// Loads again what failed of a component's code.
const RetryContext = createContext<(() => void) | null>(null);

// What a host's component throws stays in its place, with a way to try it again.
export function HostBoundary({ name, children }: { name: string; children: ReactNode }) {
    const t = useTranslator();
    const modules = usePanel()?.assetModules;
    const [tries, setTries] = useState(0);
    const retry = useCallback(() => {
        forgetFailedComponent(name);
        void retryHostPart(name, modules ?? []).then(() => setTries((count) => count + 1));
    }, [name, modules]);
    return (
        <ErrorBoundary
            resetKey={name}
            fallback={(redraw) => (
                <FailedNotice retry={redraw}>
                    <p>
                        {t('errors.component_threw')} <code className="font-mono text-foreground">{name}</code>
                    </p>
                    <p>{t('errors.descriptions.component_threw')}</p>
                </FailedNotice>
            )}
        >
            <RetryContext value={retry}>
                <Fragment key={tries}>{children}</Fragment>
            </RetryContext>
        </ErrorBoundary>
    );
}

// `children` once the asset module that lists `name` has loaded, as when a partial reload brings a component that the
// page didn't show, and `fallback` until then.
export function AfterModuleOf({
    name,
    fallback,
    children,
}: {
    name: string;
    fallback: ReactNode;
    children: ReactNode;
}) {
    const modules = usePanel()?.assetModules;
    const loading =
        registeredElement(name) || registeredComponent(name) ? undefined : moduleLoading(name, modules ?? []);
    if (!loading) return children;
    return (
        <Suspense fallback={fallback}>
            <Settled loading={loading}>{children}</Settled>
        </Suspense>
    );
}

function Settled({ loading, children }: { loading: Promise<void>; children: ReactNode }) {
    use(loading);
    return children;
}

function RegisteredComponent<P extends object>({ name, props, fallback }: Required<Props<P>>) {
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
    const modules = usePanel()?.assetModules ?? [];
    const retry = use(RetryContext);
    const t = useTranslator();
    const notice = (
        <>
            <p>
                {t('forms.unknown_component')} <code className="font-mono text-foreground">{name}</code>
            </p>
            <p>{describeMissing(t, name, modules, isBroken)}</p>
        </>
    );
    if (retry && (isBroken || hasFailedModule(name, modules)))
        return <FailedNotice retry={retry}>{notice}</FailedNotice>;
    return (
        <div role="alert" className="rounded-lg border p-3 text-sm text-muted-foreground">
            {notice}
        </div>
    );
}
