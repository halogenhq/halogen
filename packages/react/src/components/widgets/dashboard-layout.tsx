import { keepPageOnRefusal, type Dashboard, type Widget } from '@halogenhq/core';
import {
    addWidget,
    arrangeDashboard,
    customizedSpans,
    glide,
    gridWidth,
    menuBeside,
    moveWidget,
    orderWidgets,
    removeWidget,
    resetDashboard,
    resizeWidget,
    showLastWidget,
    widgetLabel,
    widthChoices,
    type LayoutChange,
} from '@halogenhq/core/dashboard-layout';
import { gridColumns, gridItem } from '@halogenhq/core/grid';
import { announce } from '@ui-sdk/core';
import { MoreHorizontalIcon, PlusIcon, RotateCcwIcon } from 'lucide-react';
import {
    Component,
    useEffect,
    useId,
    useRef,
    useState,
    type ComponentProps,
    type CSSProperties,
    type ReactElement,
    type ReactNode,
    type RefObject,
} from 'react';
import { flushSync } from 'react-dom';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { GridLayout } from '@/components/fields/grid';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { NoWidgets } from '@/components/widgets/customize-dashboard';
import { WidgetCard } from '@/components/widgets/widget';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { toastErrors } from '@/lib/writes';

function useArranging(dashboard: Dashboard) {
    const t = useTranslator();
    const latest = useRef(dashboard);
    useEffect(() => {
        latest.current = dashboard;
    });
    const refusal = { onError: toastErrors, onHttpException: keepPageOnRefusal(t, toast) };
    return {
        arrange: (change: LayoutChange) => arrangeDashboard(() => latest.current, change, refusal),
        reset: () => resetDashboard(() => latest.current, refusal),
    };
}

// The widgets of the dashboard that the user customizes, each with a handle and a menu. What they show stays still, so
// that a finger on a chart opens nothing, and the page asks for no data of theirs again.
export function CustomizedWidgets({ dashboard }: { dashboard: Dashboard }) {
    const t = useTranslator();
    const { arrange } = useArranging(dashboard);
    const instructions = useId();
    const { widgets } = dashboard;
    const root = useRef<HTMLDivElement>(null);
    useShowAdded(root, widgets);
    if (widgets.length === 0) return <NoWidgets />;
    const tracks = gridColumns(dashboard.columns);
    const spans = customizedSpans(tracks, widgets);
    const byName = new Map(widgets.map((widget, index) => [widget.name, { widget, columnSpan: spans[index] }]));
    const move = (widget: Widget, by: 1 | -1) => {
        arrange(moveWidget(widget.name, by));
        const position = widgets.indexOf(widget) + 1 + by;
        announce(t('forms.fields.sortable.drop', { label: widgetLabel(widget), position, total: widgets.length }));
    };
    return (
        // The first widget's tools stand half above it, under the page's buttons.
        <div ref={root} className="max-sm:pt-5 pointer-coarse:pt-5">
            <Gliding root={root} widgets={widgets} />
            <SortableInstructions id={instructions} />
            <SortableList
                keys={widgets.map(({ name }) => name)}
                onReorder={(names) => arrange(orderWidgets(names))}
                orientation="grid"
                preview
                step={(commit) => {
                    const play = glide(root.current);
                    flushSync(commit);
                    play();
                }}
            >
                {(order) => (
                    <GridLayout columns={tracks} className="gap-4">
                        {order.map((name) => {
                            const placed = byName.get(name);
                            if (!placed) return null;
                            const { widget, columnSpan } = placed;
                            const span = gridItem(tracks, { columnSpan }, 1);
                            const index = widgets.indexOf(widget);
                            return (
                                <SortableItem
                                    key={name}
                                    value={name}
                                    className={cn(
                                        'relative min-w-0 rounded-xl data-dragging:opacity-40 data-dragging:shadow-none data-drag-preview:shadow-lg',
                                        span.className,
                                    )}
                                    style={span.style as CSSProperties}
                                >
                                    <div className="absolute end-3 top-0 z-1 flex -translate-y-1/2 items-center rounded-lg border bg-popover text-popover-foreground shadow-xs pointer-coarse:gap-4 pointer-coarse:px-2">
                                        <SortableHandle
                                            value={name}
                                            label={widgetLabel(widget)}
                                            instructions={instructions}
                                        />
                                        <WidgetMenu
                                            dashboard={dashboard}
                                            widget={widget}
                                            isFirst={index === 0}
                                            isLast={index === widgets.length - 1}
                                            arrange={arrange}
                                            onMove={(by) => move(widget, by)}
                                        />
                                    </div>
                                    <div
                                        inert
                                        className="group/still h-full opacity-60 in-data-drag-preview:opacity-100"
                                    >
                                        <WidgetCard widget={widget} still />
                                        {/* What a widget that draws nothing would leave without a place. */}
                                        <p className="hidden h-20 items-center justify-center rounded-xl border border-dashed px-4 text-sm group-has-[section:empty]/still:flex">
                                            {widgetLabel(widget)}
                                        </p>
                                    </div>
                                </SortableItem>
                            );
                        })}
                    </GridLayout>
                )}
            </SortableList>
        </div>
    );
}

type GlidingProps = { root: RefObject<HTMLElement | null>; widgets: Widget[] };

// The widgets glide to their places as the layout changes other than by a drag. React hands what the page was before a
// change to a class alone.
class Gliding extends Component<GlidingProps> {
    override getSnapshotBeforeUpdate({ widgets }: GlidingProps) {
        return widgets === this.props.widgets ? null : glide(this.props.root.current);
    }

    override componentDidUpdate(_props: GlidingProps, _state: unknown, play: (() => void) | null) {
        play?.();
    }

    override render(): ReactNode {
        return null;
    }
}

function useShowAdded(root: { current: HTMLElement | null }, widgets: Widget[]) {
    const count = useRef(widgets.length);
    useEffect(() => {
        const added = widgets.length === count.current + 1;
        count.current = widgets.length;
        if (added) showLastWidget(root.current);
    }, [root, widgets]);
}

type MenuProps = {
    dashboard: Dashboard;
    widget: Widget;
    isFirst: boolean;
    isLast: boolean;
    arrange: (change: LayoutChange) => void;
    onMove: (by: 1 | -1) => void;
};

function WidgetMenu({ dashboard, widget, isFirst, isLast, arrange, onMove }: MenuProps) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const label = widgetLabel(widget);
    const trigger = useRef<HTMLButtonElement>(null);
    // What takes the focus as the menu closes, once the widget has left with its menu.
    const next = useRef<HTMLElement | null>(null);
    const [room, setRoom] = useState(0);
    const { choices, value } = widthChoices(dashboard.columns, widget, room, t);
    const remove = () => {
        next.current = menuBeside(trigger.current);
        arrange(removeWidget(widget.name));
        announce(t('widgets.layout.removed', { label }));
    };
    return (
        <DropdownMenu
            presentation={phone ? 'sheet' : 'popover'}
            onOpenChange={(open) => {
                if (open) setRoom(gridWidth(trigger.current));
            }}
        >
            <NameTip
                name={t('widgets.layout.menu', { label })}
                render={
                    <DropdownMenuTrigger
                        ref={trigger}
                        data-widget-menu=""
                        render={<Button variant="ghost" size="icon-sm" />}
                    />
                }
            >
                <MoreHorizontalIcon aria-hidden="true" />
            </NameTip>
            <DropdownMenuContent
                align="end"
                className="responsive-dialog data-[presentation=popover]:w-44"
                finalFocus={() => next.current ?? trigger.current}
            >
                {choices.length > 0 && (
                    <>
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>{t('widgets.layout.width')}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup
                                value={value}
                                onValueChange={(chosen) => {
                                    const choice = choices.find((one) => one.value === chosen);
                                    if (!choice) return;
                                    arrange(resizeWidget(widget.name, choice.span));
                                    announce(t('widgets.layout.resized', { label, width: choice.label }));
                                }}
                            >
                                {choices.map((choice) => (
                                    <DropdownMenuRadioItem key={choice.value} value={choice.value} closeOnSelect>
                                        {choice.label}
                                    </DropdownMenuRadioItem>
                                ))}
                            </DropdownMenuRadioGroup>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                    </>
                )}
                <DropdownMenuItem disabled={isFirst} onSelect={() => onMove(-1)}>
                    {t('widgets.layout.move_earlier')}
                </DropdownMenuItem>
                <DropdownMenuItem disabled={isLast} onSelect={() => onMove(1)}>
                    {t('widgets.layout.move_later')}
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem onSelect={remove}>{t('widgets.layout.remove')}</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

export function LayoutTools({
    dashboard,
    size,
}: {
    dashboard: Dashboard;
    size: ComponentProps<typeof Button>['size'];
}) {
    const t = useTranslator();
    const { arrange, reset } = useArranging(dashboard);
    const [asking, setAsking] = useState(false);
    const resetButton = useRef<HTMLButtonElement>(null);
    const { hidden, customized = false } = dashboard.layout!;
    const add = (widget: Widget) => {
        arrange(addWidget(widget.name));
        announce(t('widgets.layout.added', { label: widgetLabel(widget) }));
    };
    return (
        <>
            <ToolButton
                name={t('widgets.layout.reset')}
                icon={<RotateCcwIcon aria-hidden="true" />}
                ref={resetButton}
                variant="ghost"
                size={size}
                disabled={!customized}
                focusableWhenDisabled
                onClick={() => setAsking(true)}
            />
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={
                        <ToolButton
                            name={t('widgets.layout.add')}
                            icon={<PlusIcon aria-hidden="true" />}
                            variant="outline"
                            size={size}
                            disabled={hidden.length === 0}
                            focusableWhenDisabled
                        />
                    }
                />
                <DropdownMenuContent align="end" className="w-max max-w-(--available-width)">
                    {hidden.map((widget) => (
                        <DropdownMenuItem key={widget.name} onSelect={() => add(widget)}>
                            {widgetLabel(widget)}
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuContent>
            </DropdownMenu>
            <ConfirmDialog
                open={asking}
                onClose={() => setAsking(false)}
                title={t('widgets.layout.reset_title')}
                description={t('widgets.layout.reset_description')}
                submit={t('widgets.layout.reset')}
                onConfirm={() => {
                    reset();
                    announce(t('widgets.layout.was_reset'));
                }}
                finalFocus={() => resetButton.current}
            />
        </>
    );
}

type ToolProps = Omit<ComponentProps<typeof Button>, 'children'> & { name: string; icon: ReactElement };

// The icon alone beside a phone's title.
function ToolButton({ name, icon, className, ...props }: ToolProps) {
    return (
        <Button className={cn('aria-disabled:opacity-50 max-sm:aspect-square max-sm:px-0', className)} {...props}>
            {icon}
            <span className="max-sm:sr-only">{name}</span>
        </Button>
    );
}
