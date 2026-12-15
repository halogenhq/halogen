import { describeMissing, registeredElement } from '@halogenhq/core/registry';
import { usePage } from '@inertiajs/react';
import { type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { HostElement } from '@/components/host-element';
import { useTranslator } from '@/lib/i18n';
import { hostComponent } from '@/lib/registry';

type Props<P> = {
    /** The name that the host's asset module registers the component under. */
    name: string;
    props: P;
    /** What shows while the component's chunk loads. */
    fallback?: ReactNode;
};

/**
 * The host's component registered as `name`, with `props`, loaded on its first render: a React component
 * (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset module
 * registers it or its code fails to load.
 */
export function HostComponent<P extends object>({ name, props, fallback = null }: Props<P>) {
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

/**
 * A component that no built-in renders and no asset module registers, such as a plugin's, or whose code failed to load
 * (`isBroken`): a notice that names it and says why (`describeMissing`).
 */
export function UnknownComponent({ name, isBroken = false }: { name: string; isBroken?: boolean }) {
    const { panel } = usePage().props;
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
