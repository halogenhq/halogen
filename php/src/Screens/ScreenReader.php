<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Closure;
use Halogen\Action\InputClass;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Tools\Arguments;
use Halogen\Ai\Tools\Reach;
use Halogen\Ai\Tools\Tool;
use Halogen\Assistant\Fields;
use Halogen\Assistant\OfferedWidget;
use Halogen\Form\OfferedRecords;
use Halogen\Http\ListQuery;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordViews;
use Halogen\Http\RelatedCells;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramGate;
use Halogen\Schema\ScreenChartData;
use Halogen\Schema\ScreenPartData;
use Halogen\Schema\ScreenPartKind;
use Halogen\Schema\ScreenRecordData;
use Halogen\Schema\ScreenStatsData;
use Halogen\Schema\ScreenTableData;
use Halogen\Schema\ScreenWidgetData;
use Halogen\Schema\Stat;
use Halogen\Schema\StatsOverview;
use Halogen\Table\Column;
use Halogen\Widgets\WidgetProps;
use Halogen\Widgets\WidgetTables;
use Illuminate\Contracts\Container\Container;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Throwable;

/**
 * Reads a screen as its viewer, through the gates of the assistant's tools.
 *
 * @internal
 */
final readonly class ScreenReader
{
    private ScreenAggregates $aggregates;

    private ScreenLists $lists;

    private CardParts $cards;

    /** @param bool $isCard Whether an AI client draws the parts, which reach no server from there. */
    public function __construct(
        private Reach $reach,
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ProgramGate $gate,
        private WidgetTables $tables,
        private WidgetProps $widgets,
        private RecordViews $views,
        private RelatedCells $pages,
        Container $container,
        private bool $isCard = false,
    ) {
        $this->lists = $container->make(ScreenLists::class, ['reach' => $reach]);
        $this->aggregates = $container->make(ScreenAggregates::class, ['reach' => $reach, 'lists' => $this->lists]);
        $this->cards = $container->make(CardParts::class);
    }

    /** @return list<OfferedWidget<*>> Those that the viewer may see. */
    public function widgets(): array
    {
        return array_values(array_filter($this->panel->assistant->widgets ?? [], fn (OfferedWidget $offered): bool => $this->widgets->isOpen($offered->placed)));
    }

    /** @param array<string, mixed> $screen What the contract's `Screen` holds, once it has no fault of its own. */
    public function read(array $screen): ReadScreen
    {
        $fields = Fields::of($screen);
        $faults = ScreenSchema::faults($screen);
        $parts = [];
        if ($faults === []) {
            foreach ($fields->each('parts') as $at => $part) {
                try {
                    $parts[] = $this->part($part, "parts[{$at}]");
                } catch (Unreadable $unreadable) {
                    $parts[] = null;
                    array_push($faults, ...$unreadable->faults);
                }
            }
        }

        return new ReadScreen($fields, $parts, $faults);
    }

    /**
     * The data of one part. None of a part with a fault, which its page shows as a notice.
     *
     * @param  array<string, mixed>  $screen
     */
    public function answer(array $screen, int $at, Request $request): JsonResponse
    {
        return response()->json($this->data($screen, $at, $request) ?? abort(404), headers: ['Cache-Control' => 'private, no-store'], options: JSON_PRESERVE_ZERO_FRACTION);
    }

    /**
     * @param  array<string, mixed>  $screen
     * @return ScreenPartData|array<string, mixed>|null
     */
    private function data(array $screen, int $at, Request $request): ScreenPartData|array|null
    {
        $part = Fields::of($screen)->each('parts')[$at] ?? null;
        if ($part === null || ScreenSchema::faults($screen) !== []) {
            return null;
        }
        try {
            $read = $this->part($part, "parts[{$at}]")->data;
        } catch (Unreadable) {
            return null;
        }

        return $read === null ? null : $read($request)[0];
    }

    /** @throws Unreadable */
    private function part(Fields $part, string $path): ReadPart
    {
        return match (ScreenPartKind::from($part->text('type'))) {
            ScreenPartKind::Table => $this->table($part, $path),
            ScreenPartKind::Stats => $this->stats($part, $path),
            ScreenPartKind::Chart => $this->chart($part, $path),
            ScreenPartKind::Record => $this->record($part, $path),
            ScreenPartKind::Widget => $this->widget($part, $path),
            default => new ReadPart(ScreenPartKind::Text),
        };
    }

    private function table(Fields $part, string $path): ReadPart
    {
        [$at, $table, $query] = $this->lists->asked($part, $path);
        $resource = $at->resource;
        if ($this->isCard) {
            self::refuseRepresented($at, $path, Tool::ListRecords);
        }
        $names = $part->texts('columns');
        $unknown = array_diff($names, $table->columnNames());
        if ($unknown !== []) {
            throw new Unreadable(array_map(
                fn (string $name, int $index): Fault => new Fault("{$path}.columns[{$index}]", Unreadable::column($name, $table->columnNames())),
                $unknown,
                array_keys($unknown),
            ));
        }
        $filters = array_map(ListQuery::written(...), $part->map('filters'));
        $opens = array_filter([
            'tab' => $part->textOr('tab'),
            'search' => $part->textOr('search'),
            'sort' => $part->textOr('sort'),
            'group' => $part->textOr('group'),
            'per_page' => isset($part->values['per_page']) ? (string) $query->perPage : null,
            'filter' => $filters,
        ], fn (mixed $value): bool => $value !== null && $value !== []);
        $shown = $names === [] ? $table : $table->named($names);
        $listUrl = $resource->hasPages() && $resource->parentResource() === null ? $this->resources->url($resource, 'index', query: $opens, isAbsolute: $this->isCard) : null;
        if ($this->isCard) {
            $draws = array_values(array_map(fn (Column $column): string => $column->name(), array_filter($shown->columns, fn (Column $column): bool => CardParts::draws($at, $column))));
            $drawn = $shown->only($draws);

            return new ReadPart(ScreenPartKind::Table, function () use ($at, $drawn, $query, $listUrl): array {
                [$page, $count] = $this->cards->table($at, $drawn, $query, $listUrl ?? $this->panel->url(), $this->names(...));

                return [new ScreenTableData($page), [new ShownFigure($at->resource->pluralModelLabel(), $count)]];
            }, listUrl: $listUrl, notDrawn: array_values(array_diff($names, $draws)));
        }

        return new ReadPart(
            ScreenPartKind::Table,
            function (Request $request) use ($resource, $shown, $opens): array {
                $page = $this->tables->ofScreen($resource, $shown, $opens, $request);
                $records = Fields::of($page['records'] ?? null);
                $count = $records->values['total'] ?? null;

                return [['type' => ScreenPartKind::Table, 'table' => $page], [new ShownFigure($resource->pluralModelLabel(), is_int($count) ? $count : count($records->list('data')))]];
            },
            listUrl: $listUrl,
        );
    }

    private function stats(Fields $part, string $path): ReadPart
    {
        $stats = $faults = [];
        foreach ($part->each('stats') as $at => $stat) {
            try {
                $stats[] = $this->aggregates->stat($stat, "{$path}.stats[{$at}]");
            } catch (Unreadable $unreadable) {
                array_push($faults, ...$unreadable->faults);
            }
        }
        if ($faults !== []) {
            throw new Unreadable($faults);
        }

        return new ReadPart(ScreenPartKind::Stats, function () use ($stats): array {
            $read = array_map(fn (Closure $stat): Stat => $stat(), $stats);

            return [new ScreenStatsData(new StatsOverview($read)), array_map(ShownFigure::ofStat(...), $read)];
        });
    }

    private function chart(Fields $part, string $path): ReadPart
    {
        $chart = $this->aggregates->chart($part, $path);

        return new ReadPart(ScreenPartKind::Chart, function () use ($chart): array {
            [$drawn, $figures] = $chart();

            return [new ScreenChartData($drawn->toSchema()), $figures];
        });
    }

    private function record(Fields $part, string $path): ReadPart
    {
        try {
            $asked = Arguments::of(Tool::GetRecord, array_intersect_key($part->values, ['resource' => true, 'parent' => true, 'key' => true]));
            $at = $this->reach->target($asked, ProgramOperation::View);
        } catch (Throwable $refused) {
            throw Unreadable::of($refused, "{$path}.resource");
        }
        $record = RecordQuery::ofRoute($at->resource, $asked->required('key'))->first();
        if ($record === null || ! $this->gate->reads($at, $record)) {
            throw Unreadable::at("{$path}.key", 'No such record, or none that you may read.');
        }

        if ($this->isCard) {
            self::refuseRepresented($at, $path, Tool::GetRecord);

            return new ReadPart(ScreenPartKind::Record, fn (): array => [new ScreenRecordData($this->cards->record($at, $record, $this->names(...))), []], pageUrl: $this->pages->page($at->resource, $record));
        }

        return new ReadPart(ScreenPartKind::Record, fn (): array => [new ScreenRecordData($this->views->of($at->resource, $record)), []]);
    }

    /** Whether the program reads the records that a field chooses, by whose titles a card shows them. */
    private function names(OfferedRecords $offered): bool
    {
        $resource = $this->resources->ofModel($offered->model);
        $related = $resource === null ? null : $this->reach->resources()[$resource->slug()] ?? null;

        return $related !== null && $related->access->withheld === [] && $related->representation() === null && $this->reach->can($related, ProgramOperation::View);
    }

    /**
     * A resource that says itself what a program reads of a record has no columns to draw.
     *
     * @throws Unreadable
     */
    private static function refuseRepresented(Exposed $at, string $path, Tool $reads): void
    {
        if ($at->representation() !== null) {
            throw Unreadable::at("{$path}.resource", "No screen shows these records. Read them with {$reads->value}.");
        }
    }

    private function widget(Fields $part, string $path): ReadPart
    {
        $name = $part->text('widget');
        $offered = array_find($this->panel->assistant->widgets ?? [], fn (OfferedWidget $offered): bool => $offered->name() === $name);
        $refused = $offered === null ? [] : InputClass::refusals($offered->filters, $part->map('filters'));
        if ($refused !== []) {
            throw new Unreadable(array_map(fn (string $message, string $filter): Fault => new Fault("{$path}.filters.{$filter}", $message), $refused, array_keys($refused)));
        }
        $read = $offered === null ? null : $this->widgets->alone($offered->placed, InputClass::make($offered->filters, $part->map('filters')));
        if ($read === null) {
            throw Unreadable::at("{$path}.widget", "No widget `{$name}` is open to you.");
        }
        [$schema, $data] = $read;

        return new ReadPart(
            ScreenPartKind::Widget,
            fn (Request $request): array => [new ScreenWidgetData($data($request)), []],
            component: $schema->component,
            heading: is_string($schema->heading) ? $schema->heading : null,
        );
    }
}
