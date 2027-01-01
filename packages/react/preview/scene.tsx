import {
    recordTitle,
    recordUrl,
    type ActionsEndpoint,
    type ActionView,
    type EntryAction,
    type HalogenLayoutDetail,
    isMember,
} from '@halogenhq/core';
import { recordActionRun } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { withLazyStates } from '@halogenhq/core/table';
import {
    allowed,
    isScene,
    listProps,
    type ActionScene,
    type CustomPageScene,
    type FormScene,
    type ListScene,
    type MenuScene,
    type NotificationScene,
    scenePage,
    type Scene,
} from '@halogenhq/conformance/scene';
import { usePage } from '@inertiajs/react';
import {
    createElement,
    lazy,
    useEffect,
    useEffectEvent,
    useRef,
    useState,
    type ComponentType,
    type ReactNode,
} from 'react';
import { Loading, Suspense } from '@/components/suspense';
import { useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActionBar, useResourceActions } from '@/components/actions/header-actions';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { DataTable } from '@/components/table/data-table';
import { FormRenderer } from '@/components/form/form-renderer';
import { HostElement } from '@/components/host-element';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { NavUser } from '@/components/shell/nav-user';
import { RelationManagerTable } from '@/components/relation-managers/relation-manager-table';
import { RenderHook } from '@/components/render-hook';
import { TenantMenu } from '@/components/shell/tenant-menu';
import { Toaster, toaster } from '@/components/toaster';
import { SidebarProvider } from '@/components/ui/sidebar';
import { Widgets } from '@/components/widgets/widget';
import { useFormStore } from '@/hooks/use-form-store';
import AppLayout from '@/layouts/app-layout';
import { useTranslator } from '@/lib/i18n';
import { halogenPage } from '@/lib/panel-app';
import { PanelProvider } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import type { LayoutProps, PageLayout } from '@/types';

/*
 * A scene of `@halogenhq/conformance`, drawn with the components that the panel's pages draw it with, on a page of the
 * panel without a server: the renderer's binding of the conformance suites mounts it, and so does the docs' preview
 * frame, which draws the scene that a docs page's sample emits.
 */

// Drawn as the View page draws an entry's or a section's action, with no server to run it on.
function shownAction(view?: ActionView) {
    return ({ action, state }: EntryAction) =>
        state && (
            <ActionTrigger
                action={action}
                state={state}
                view={view ?? (action.icon ? 'iconButton' : 'link')}
                running={false}
                onRun={() => {}}
            />
        );
}

export function SceneView({ scene }: { scene: Scene }) {
    const press = 'props' in scene ? scene.props?.press : undefined;
    return (
        <PanelProvider>
            {press ? (
                <Opened press={press}>
                    <SceneContent scene={scene} />
                </Opened>
            ) : (
                <SceneContent scene={scene} />
            )}
        </PanelProvider>
    );
}

function SceneContent({ scene }: { scene: Scene }) {
    if (isScene(scene, 'notification')) return <Toasts scene={scene} />;
    if (isScene(scene, 'menu')) return <Menu scene={scene} />;
    if (isScene(scene, 'action')) return <ActionPage scene={scene} />;
    if (isScene(scene, 'form')) return <FormPage scene={scene} />;
    if (isScene(scene, 'infolist')) {
        return (
            <InfolistRenderer
                infolist={scene.infolist}
                record={scene.record}
                entryUrls={scene.props?.entryUrls ?? {}}
                renderSuffixAction={shownAction()}
                renderHeaderAction={shownAction('button')}
            />
        );
    }
    if (isScene(scene, 'list')) return <ListPage scene={scene} />;
    if (isScene(scene, 'widgets')) return <Widgets widgets={scene.widgets} />;
    if (isScene(scene, 'renderHook')) return <RenderHook hook={scene.hook} />;
    if (isScene(scene, 'customPage')) return <CustomPage scene={scene} />;
    return <WholePage scene={scene} />;
}

// Where the top bar places it.
function Menu({ scene }: { scene: MenuScene }) {
    return (
        <SidebarProvider>
            {scene.menu === 'user' ? <NavUser placement="topbar" /> : <TenantMenu placement="topbar" />}
        </SidebarProvider>
    );
}

function FormPage({ scene }: { scene: FormScene }) {
    const { form, operation, record } = scene;
    const actions: ActionsEndpoint = {
        url: '/admin/posts/form-actions',
        action: 'create',
        states: scene.props?.formActions ?? {},
    };
    const store = useFormStore({
        components: form.components,
        operation,
        record: operation === 'create' ? undefined : record,
        errors: scene.props?.errors,
        live: scene.props?.live,
        actions,
    });
    const fields = (
        <FormRenderer
            store={store}
            resourceUrl="/admin/posts"
            columns={form.columns}
            optionLabels={scene.props?.optionLabels}
            entryUrls={scene.props?.entryUrls}
            recordKey={operation === 'create' ? undefined : '1'}
            files={{
                target: { resource: 'posts', record: operation === 'create' ? undefined : '1' },
                urls: scene.props?.fileUrls,
                downloadUrls: scene.props?.downloadUrls,
                details: scene.props?.fileDetails,
            }}
            tableOfContents={form.tableOfContents}
        />
    );
    return scene.open ? <Opened field={scene.open}>{fields}</Opened> : fields;
}

// The room that a popup has under what opens it, past which it scrolls, and the space under a shorter one.
const POPUP_ROOM = 304;
const POPUP_MARGIN = 24;

// What a popup as tall as the window gets, such as a slide-over: one that followed it would grow for ever.
const WINDOW_TALL = 480;

const POPUP = ['listbox', 'menu', 'dialog', 'alertdialog'].map((role) => `[role="${role}"]`).join();

function shownPopup() {
    const last = [...document.querySelectorAll<HTMLElement>(POPUP)].at(-1);
    return last?.childElementCount ? last : undefined;
}

function enabledButton(name: string) {
    return [...document.querySelectorAll<HTMLElement>('button, [role="button"], [role="menuitem"], [role="tab"]')].find(
        (button) =>
            button.checkVisibility() &&
            !button.matches(':disabled, [aria-disabled="true"]') &&
            (button.getAttribute('aria-label') ?? button.textContent?.trim()) === name,
    );
}

// How long the page that embeds the frame has to give it the height that it asks for.
const FRAME_WAIT = 400;

const CONTROL_WAIT = 5000;

// Its foot from the document's top, by its offsets, as its box grows while it enters. A menu inside another counts from it.
function footOf(popup: HTMLElement) {
    let foot = popup.offsetHeight;
    for (let box: Element | null = popup; box instanceof HTMLElement; box = box.offsetParent) foot += box.offsetTop;
    return foot;
}

// Opens the field's list as the keyboard does, or presses the named buttons in order, each once it has drawn. The box
// reserves room under its content first, and again under a button inside a popup, as a popup without room under its
// control opens above it. It then fits the popups, which sit over the page rather than in its flow. The scene counts as
// loading until then.
function Opened({ field, press = [], children }: { field?: string; press?: string[]; children: ReactNode }) {
    const box = useRef<HTMLDivElement>(null);
    const [height, setHeight] = useState(0);
    const [reserved, setReserved] = useState(0);
    const [opened, setOpened] = useState(false);
    const start = useEffectEvent(() => {
        const names = [...press];
        // From the moment that a button is found until its press has drawn what it opens. A popup that stands
        // meanwhile is an earlier press's.
        let isPressing = false;
        let control: HTMLElement | undefined;
        let popup: HTMLElement | undefined;
        const heightTo = (foot: number) => foot - box.current!.getBoundingClientRect().top;
        const resizes = new ResizeObserver(() => {
            if (!control || !popup) return;
            if (popup.offsetHeight >= innerHeight) {
                setHeight(WINDOW_TALL);
                setOpened(true);
                return;
            }
            const bottom = footOf(popup) + POPUP_MARGIN;
            const room = popup.ariaModal === 'true' ? bottom : control.getBoundingClientRect().bottom + POPUP_ROOM;
            // A shorter frame shortens a long popup, so the box never shrinks.
            setHeight((height) => Math.max(height, heightTo(Math.min(bottom, room))));
            setOpened(true);
        });
        const look = () => {
            if (isPressing) return;
            if (field && !control) {
                control = box.current!.querySelector<HTMLElement>(`#${CSS.escape(field)}:not(:disabled)`) ?? undefined;
                control?.focus({ preventScroll: true });
                control?.dispatchEvent(
                    new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }),
                );
            }
            const button = names.length ? enabledButton(names[0]) : undefined;
            if (button) {
                const name = names.shift()!;
                control = button;
                isPressing = true;
                const inside = button.closest(POPUP) !== null;
                if (inside) setReserved(heightTo(button.getBoundingClientRect().bottom + POPUP_ROOM));
                setTimeout(() => button.click(), inside ? FRAME_WAIT : 0);
                setTimeout(
                    () => {
                        isPressing = false;
                        // A table draws its rows again once it knows its width, which drops the button that was pressed.
                        const isDropped = !button.isConnected && !shownPopup();
                        if (isDropped) names.unshift(name);
                        const isLast = !names.length;
                        look();
                        // A press that opens nothing, as one that adds an item.
                        if (isLast && !popup) setOpened(true);
                    },
                    500 + (inside ? FRAME_WAIT : 0),
                );
                return;
            }
            if (popup?.isConnected || names.length || !control) return;
            const last = shownPopup();
            if (!last) return;
            popup = last.closest<HTMLElement>('[data-slot$="-content"]') ?? last;
            resizes.observe(popup);
        };
        const changes = new MutationObserver(look);
        let missing: ReturnType<typeof setTimeout> | undefined;
        const begin = () => {
            clearTimeout(waiting);
            removeEventListener('resize', grown);
            changes.observe(document.body, {
                attributeFilter: ['disabled'],
                childList: true,
                subtree: true,
            });
            look();
            // A narrow page may not have the control, as a phone's list keeps its views under Display.
            missing = setTimeout(() => control || setOpened(true), CONTROL_WAIT);
        };
        const grown = () => {
            if (innerHeight >= document.documentElement.getBoundingClientRect().height) begin();
        };
        const waiting = setTimeout(begin, FRAME_WAIT);
        addEventListener('resize', grown);
        return () => {
            clearTimeout(waiting);
            clearTimeout(missing);
            removeEventListener('resize', grown);
            changes.disconnect();
            resizes.disconnect();
        };
    });
    useEffect(() => start(), []);
    return (
        <div
            ref={box}
            style={{
                minHeight: opened ? height : reserved,
                paddingBottom: opened ? undefined : POPUP_ROOM,
            }}
        >
            {children}
            {!opened && <Loading />}
        </div>
    );
}

// A relation manager's table when the scene has header actions.
function ListPage({ scene }: { scene: ListScene }) {
    const { resource, props } = scene;
    const { can, recordActions, bulkActions, toolbarStates, query, paginator } = listProps(scene);
    if (resource.table.headerActions.length > 0) {
        return (
            <RelationManagerTable
                name="posts"
                owner={{ ...resource, slug: 'staff' }}
                record={{ id: 1, name: 'Ada Lovelace' }}
            />
        );
    }
    return (
        <DataTable
            resource={resource}
            records={withLazyStates(paginator, props?.lazyStates, resource.recordRouteKeyName)}
            can={can}
            recordActions={recordActions}
            bulkActions={bulkActions}
            toolbarStates={toolbarStates}
            query={query}
            groups={props?.groups}
            boardColumns={props?.boardColumns}
            plannerRows={props?.plannerRows}
            recordParents={props?.recordParents}
            filterIndicators={props?.filterIndicators}
            summaries={props?.allSummaries && { page: props.pageSummaries, all: props.allSummaries }}
            tabCounts={props?.tabCounts}
            searchCapped={props?.searchCapped}
            savedViews={props?.savedViews}
            url="/admin/posts"
        />
    );
}

// The page takes its title from the element's `halogen-layout`.
function CustomPage({ scene: { page: custom } }: { scene: CustomPageScene }) {
    const { title, maxContentWidth, headerActions, props } = custom.props;
    const states = allowed(headerActions);
    const [layout, setLayout] = useState<LayoutProps>({
        title,
        maxContentWidth,
        actions: headerActions.length ? <PageHeaderActions actions={headerActions} states={states} /> : undefined,
    });
    return (
        <AppLayout {...layout}>
            <Suspense>
                <HostElement
                    name={custom.component}
                    props={{ title, maxContentWidth, props }}
                    onLayout={(detail: HalogenLayoutDetail) => setLayout((current) => ({ ...current, ...detail }))}
                />
            </Suspense>
        </AppLayout>
    );
}

// Clicks the trigger of `open`, as its modal opens. The page grows to hold the modal, which the document's height
// wouldn't count, as a dialog sits over the page rather than in its flow.
function ActionPage({ scene: { actions, open, resource, record } }: { scene: ActionScene }) {
    const t = useTranslator();
    const base = `/admin/${resource.slug}`;
    const runner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        uploads: { resource: resource.slug },
    });
    const resourceActions = useResourceActions(resource, runner);
    const states = allowed(actions);
    const recordRun =
        record &&
        recordActionRun(
            {
                items: actions,
                states,
                resource,
                record,
                recordUrl: recordUrl(base, resource, record),
                resourceUrl: base,
                runner,
            },
            t,
            toast,
        ).run;
    const run = recordRun ?? resourceActions.run;
    const [height, setHeight] = useState(0);
    const openModal = useEffectEvent(() => {
        const action = actionsOf(actions).find((action) => action.name === open);
        if (action) run(action, null);
    });
    useEffect(() => openModal(), []);
    useEffect(() => {
        const observer = new MutationObserver(() => {
            const modal = document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"]');
            if (modal) setHeight(modal.scrollHeight);
        });
        observer.observe(document.body, { childList: true, subtree: true });
        return () => observer.disconnect();
    }, []);
    const title = record ? recordTitle(resource, record) : resource.navigationLabel;
    return (
        <div style={{ minHeight: height ? height + 96 : undefined }}>
            <AppLayout
                title={title}
                breadcrumbs={record ? [{ title: resource.navigationLabel, href: base }, { title }] : undefined}
                actions={<HeaderActionBar items={actions} states={states} run={run} choice="auto" />}
            >
                {runner.modal}
                {resourceActions.dialog}
            </AppLayout>
        </div>
    );
}

type Page = ComponentType<Record<string, unknown>> & { layout: (props: never) => PageLayout | LayoutProps };

const wholePages = new Map<string, ComponentType>();

// The page that Inertia renders as `name`, in its layout, with the props of the scene's page.
function wholePage(name: string): ComponentType {
    const made = wholePages.get(name);
    if (made) return made;
    const WholePage = lazy(async () => {
        const Page = (await halogenPage(name)) as unknown as Page;
        function InLayout() {
            const props = usePage().props as unknown as Record<string, unknown>;
            const given = Page.layout(props as never);
            // The error page of a guest has no layout, and a member's the panel's.
            if (!Array.isArray(given) && !isMember(props)) return <Page {...props} />;
            const [Layout, layout] = (Array.isArray(given) ? given : [AppLayout, given]) as [
                ComponentType<LayoutProps>,
                LayoutProps,
            ];
            return (
                <Layout {...layout}>
                    <Page {...props} />
                </Layout>
            );
        }
        return { default: InLayout };
    });
    wholePages.set(name, WholePage);
    return WholePage;
}

function WholePage({ scene }: { scene: Scene }) {
    return <Suspense>{createElement(wholePage(scenePage(scene).component))}</Suspense>;
}

// `bottom-4` and `top-4` in the toaster's region.
const TOAST_INSET = 16;

// Over a box as tall as the toasts' stack, since the toaster's region is fixed to the window, which is the frame, as
// tall as what it draws. The scene counts as loading until `toast()` has added every toast, which waits for the code
// that draws its icon and actions. The box takes a toast's height from its content, which keeps its size while the
// toast's box grows as it enters, and a `ResizeObserver` follows it when the frame's width or a font that loads wraps
// the text anew.
function Toasts({ scene: { toasts } }: { scene: NotificationScene }) {
    const box = useRef<HTMLDivElement>(null);
    const [height, setHeight] = useState(0);
    const [added, setAdded] = useState(false);
    const addToasts = useEffectEvent(() =>
        Promise.all(toasts.map((notification) => toast({ ...notification, duration: 'persistent' }))),
    );
    useEffect(() => {
        void addToasts().then(() => setAdded(true));
        return () => toaster.dismiss();
    }, []);
    useEffect(() => {
        const stack = box.current!;
        // An observer reports a part as soon as it watches it, when the part changes size, and once it leaves the page.
        const resizes = new ResizeObserver(() => {
            const shown = [...stack.querySelectorAll<HTMLElement>('[data-slot="toast-content"]')];
            const tallest = Math.max(0, ...shown.map((content) => content.scrollHeight));
            setHeight(tallest && tallest + (shown.length - 1) * 12 + 2 * TOAST_INSET);
        });
        const parts = new MutationObserver(() => {
            for (const part of stack.querySelectorAll('[data-slot="toast-content"] > *')) resizes.observe(part);
        });
        parts.observe(stack, { childList: true, subtree: true });
        return () => {
            parts.disconnect();
            resizes.disconnect();
        };
    }, []);
    return (
        <div ref={box} style={{ height }}>
            <Toaster />
            {!added && <Loading />}
        </div>
    );
}
