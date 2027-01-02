<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Closure;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Page;
use Halogen\Broadcasting\LivePages;
use Halogen\Http\Answers;
use Halogen\Http\ListTables;
use Halogen\Http\ResourceAccess;
use Halogen\I18n\Timezone;
use Halogen\Page as FormPage;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\Widget as Schema;
use Halogen\Schema\WidgetFailure;
use Halogen\Support\StoredName;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Traits\Localizable;
use Inertia\DeferProp;
use Inertia\Inertia;
use Throwable;

/**
 * The widgets of a page that its user sees, and the props that their data loads as.
 *
 * @internal
 */
final readonly class WidgetProps
{
    use Localizable;

    public function __construct(
        private Application $app,
        private Answers $answers,
        private ResourceAccess $access,
        private PanelDefinition $panel,
        private PanelResources $resources,
        private CurrentTenant $tenant,
        private LivePages $live,
        private ListTables $tables,
    ) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Context<NoFilters>  $context
     * @return array<string, mixed>
     */
    public function ofResource(Request $request, Resource $resource, Context $context): array
    {
        $on = fn (Placement $placed): bool => in_array($context->page, $placed->pages, true);
        [$header, $above] = $this->of($request, array_filter(self::placed($resource->headerWidgets()), $on), $context, $resource->model());
        [$footer, $below] = $this->of($request, array_filter(self::placed($resource->footerWidgets()), $on), $context, $resource->model());

        return ['headerWidgets' => $header, 'footerWidgets' => $footer, ...$above, ...$below];
    }

    /**
     * Those of a page of the host's, or of a page of the resource's record.
     *
     * @param  FormPage<Input>  $page
     * @param  \Halogen\Resource<*>|null  $resource
     * @return array<string, mixed>
     */
    public function ofPage(Request $request, FormPage $page, ?Resource $resource, ?Model $record): array
    {
        $context = new Context(subject: $record, resource: $resource);
        [$header, $above] = $this->of($request, self::placed($page->headerWidgets()), $context);
        [$footer, $below] = $this->of($request, self::placed($page->footerWidgets()), $context);

        return ['headerWidgets' => $header, 'footerWidgets' => $footer, ...$above, ...$below];
    }

    /**
     * @template TFilters of Input
     *
     * @param  array<Placement<TFilters>>  $widgets
     * @param  Context<TFilters>  $context
     * @param  class-string<Model>|null  $model  Whose policy decides where a widget names none.
     * @param  array<int|'full'|null>  $spans  The widths that the user chose, by the widget's name.
     * @return array{list<Schema>, array<string, mixed>}
     */
    public function of(Request $request, array $widgets, Context $context, ?string $model = null, array $spans = []): array
    {
        $schemas = $props = [];

        foreach ($widgets as $placed) {
            $widget = $placed->widget();

            if (! $this->isVisible($placed, $widget, $context->subject, $model)) {
                continue;
            }

            $own = $request->query->all()[$widget->name()] ?? [];
            $own = is_array($own) ? $own : [];
            $asked = $context->picking(self::filter($widget, $own['filter'] ?? null), is_string($own['range'] ?? null) ? $own['range'] : null);
            $listeners = $this->live->ofWidget($placed, $widget);
            $schemas[] = self::schema($placed, $widget, $asked, span: $spans[$widget->name()] ?? null);
            $props["widget:{$widget->name()}"] = LivePages::live(self::prop($placed, $widget, fn (): mixed => self::explained(fn (): mixed => $this->data($request, $placed, $widget, $asked))), $listeners);
        }

        return [$schemas, $props];
    }

    /** @param Placement<*> $placed */
    public function isOpen(Placement $placed): bool
    {
        return $this->isVisible($placed, $placed->widget(), null, null);
    }

    /**
     * One apart from a page, or null for a user whom it leaves out.
     *
     * @template TFilters of Input
     *
     * @param  Placement<TFilters>  $placed
     * @param  TFilters  $filters
     * @return array{Schema, Closure(Request): mixed}|null With what reads its data.
     */
    public function alone(Placement $placed, Input $filters): ?array
    {
        [$widget, $context] = [$placed->widget(), new Context($filters)];
        $context = $context->picking(self::filter($widget, null), null);

        return $this->isVisible($placed, $widget, $context->subject, null) ? [self::schema($placed, $widget, $context), fn (Request $request): mixed => $this->data($request, $placed, $widget, $context)] : null;
    }

    /**
     * @template TFilters of Input
     *
     * @param  array<class-string<Widget<TFilters>>|Placement<TFilters>>  $widgets
     * @return list<Placement<TFilters>>
     */
    public static function placed(array $widgets): array
    {
        return array_map(fn (string|Placement $widget): Placement => is_string($widget) ? new Placement($widget) : $widget, array_values($widgets));
    }

    /**
     * @param  Placement<*>  $placed
     * @param  Widget<*>  $widget
     * @param  class-string<Model>|null  $model
     */
    private function isVisible(Placement $placed, Widget $widget, ?Model $subject, ?string $model): bool
    {
        if ($placed->ability !== null && ! $this->answers->inspect($placed->ability, $placed->abilityModel ?? $subject ?? $model ?? [])->allowed()) {
            return false;
        }

        if (! $widget instanceof ResourceWidget) {
            return true;
        }

        $resource = $this->resources->all()[$widget->resource()] ?? null;

        return $resource !== null && $this->access->shares($resource) && (! $widget instanceof CalendarWidget || $this->tables->of($resource)->calendar !== null);
    }

    /**
     * @template TFilters of Input
     *
     * @param  Placement<TFilters>  $placed
     * @param  Widget<TFilters>  $widget
     * @param  Context<TFilters>  $context
     * @param  'full'|int|null  $span  The width that the user chose.
     */
    public static function schema(Placement $placed, Widget $widget, Context $context, string|int|null $span = null): Schema
    {
        return new Schema(
            component: $widget->component(),
            name: $widget->name(),
            columnSpan: $span !== null ? new Map(['default' => $span]) : $placed->columnSpan ?? $widget->defaultColumnSpan() ?? Absent::Property,
            description: $widget->description($context) ?? Absent::Property,
            eager: $placed->isEager ?: Absent::Property,
            heading: $widget->heading($context) ?? Absent::Property,
            placeholderHeight: $placed->placeholderHeight ?? Absent::Property,
            pollingInterval: $placed->pollingSeconds === null ? Absent::Property : $placed->pollingSeconds * 1000,
            visibleFrom: $placed->visibleFrom ?? Absent::Property,
            whenVisible: ! $placed->isEager && $widget->isLoadedWhenVisible() ?: Absent::Property,
        );
    }

    /**
     * @template TFilters of Input
     *
     * @param  Placement<TFilters>  $placed
     * @param  Widget<TFilters>  $widget
     * @param  Closure(): mixed  $data
     */
    private static function prop(Placement $placed, Widget $widget, Closure $data): EagerProp|VisibleProp|DeferProp
    {
        return match (true) {
            $placed->isEager => new EagerProp($data),
            $widget->isLoadedWhenVisible() => new VisibleProp($data),
            // A slow widget keeps no other waiting.
            default => Inertia::defer($data, $widget->name(), rescue: true),
        };
    }

    /**
     * In debug mode the page says why a widget failed, in place of its data.
     *
     * @param  Closure(): mixed  $data
     */
    private static function explained(Closure $data): mixed
    {
        try {
            return $data();
        } catch (Throwable $failure) {
            if (! config()->boolean('app.debug')) {
                throw $failure;
            }
            report($failure);

            return new WidgetFailure($failure->getMessage() ?: $failure::class);
        }
    }

    /**
     * @template TFilters of Input
     *
     * @param  Placement<TFilters>  $placed
     * @param  Widget<TFilters>  $widget
     * @param  Context<TFilters>  $context
     */
    private function data(Request $request, Placement $placed, Widget $widget, Context $context): mixed
    {
        if ($placed->cache === null) {
            return $widget->data($context, $request);
        }

        $locale = $this->app->getLocale();
        // The page's locale is gone by the time that Laravel computes stale data again, after the response.
        $json = Cache::flexible($this->key($request, $widget, $context), $placed->cache, fn (): string => $this->withLocale(
            $locale,
            fn (): string => json_encode($widget->data($context, $request), JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION),
        ));

        return json_decode($json, flags: JSON_THROW_ON_ERROR);
    }

    /**
     * What the data may depend on, the user first, since what one user sees isn't another's to see.
     *
     * @template TFilters of Input
     *
     * @param  Widget<TFilters>  $widget
     * @param  Context<TFilters>  $context
     */
    private function key(Request $request, Widget $widget, Context $context): string
    {
        $tenant = $this->tenant->get()?->getKey();

        return StoredName::key('halogen:widget', json_encode([
            $this->panel->id,
            $widget::class,
            Auth::id(),
            $tenant,
            // The pages of a table link to where it shows.
            $request->url(),
            $context->recordKey(),
            InputClass::values($context->filters),
            $request->query->all()[$widget->name()] ?? null,
            $context->tableQuery(),
            $this->app->getLocale(),
            Timezone::current(),
        ], JSON_THROW_ON_ERROR));
    }

    /** @param Widget<*> $widget */
    private static function filter(Widget $widget, mixed $asked): string
    {
        $offered = $widget instanceof ChartWidget ? array_map(strval(...), array_keys($widget->filters())) : [];

        return is_string($asked) && in_array($asked, $offered, true) ? $asked : $offered[0] ?? '';
    }
}
