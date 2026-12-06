import { registeredElement } from '@halogenhq/core/registry';
import { Suspense, type ReactNode } from 'react';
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
 * registers it.
 */
export function HostComponent<P extends object>({ name, props, fallback = null }: Props<P>) {
    if (registeredElement(name)) {
        return (
            <Suspense fallback={fallback}>
                <HostElement name={name} props={props} />
            </Suspense>
        );
    }
    const Component = hostComponent<P>(name);
    if (!Component) return <UnknownComponent name={name} />;
    return (
        <Suspense fallback={fallback}>
            <Component {...props} />
        </Suspense>
    );
}

/** A component that no built-in renders and no asset module registers, such as a plugin's. */
export function UnknownComponent({ name }: { name: string }) {
    const t = useTranslator();
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            {t('forms.unknown_component')} <code className="font-mono text-foreground">{name}</code>
        </div>
    );
}
