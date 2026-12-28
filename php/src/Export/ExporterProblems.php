<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\DeclarationCheck;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\OpenSpout;
use Halogen\Table\Computed;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns and the formats of an export.
 *
 * @internal
 */
final readonly class ExporterProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param Resource<*> $resource */
    public function exporter(string $at, Resource $resource, Exporter $exporter): void
    {
        if ($exporter->timeout !== null) {
            $this->check->exportTimeouts[$at] = $exporter->timeout;
        }
        foreach (DeclarationCheck::twice(array_map(fn (Format $format): string => $format->id(), $exporter->formats)) as $id) {
            $this->check->problems[] = "{$at}: two formats are [{$id}].";
        }
        foreach ($exporter->formats as $format) {
            if (preg_match('/^[a-z0-9]+$/D', $format->extension()) !== 1) {
                $this->check->problems[] = "{$at}: the format [{$format->id()}] has the extension [{$format->extension()}]. Give lower case letters and digits, without a dot.";
            }
            if ($format->label() === null && ! in_array($format->id(), ['csv', 'xlsx'], true)) {
                $this->check->problems[] = "{$at}: the format [{$format->id()}] has no label().";
            }
        }
        $workbooks = app(OpenSpout::class)->problem();
        if ($workbooks !== null && array_any($exporter->formats, fn (Format $format): bool => $format instanceof Xlsx)) {
            $this->check->problems[] = "{$at}: {$workbooks}";
        }
        foreach (DeclarationCheck::twice(array_map(fn (ExportColumn $column): string => $column->name(), $exporter->columns)) as $name) {
            $this->check->problems[] = "{$at}: two columns are [{$name}].";
        }
        foreach ($exporter->columns as $column) {
            $this->exportColumn("{$at}: [{$column->name()}]", $resource, $column->column);
        }
    }

    /**
     * @param  Resource<*>  $resource
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed  $column
     */
    private function exportColumn(string $at, Resource $resource, ModelColumn|RelatedColumn|Aggregate|Computed $column): void
    {
        if ($column instanceof Computed || $resource instanceof ManagedResource && ManagedResource::isOfJoinRow($column)) {
            return;
        }
        if ($column->model() !== $resource->model()) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        if ($column instanceof Aggregate) {
            $this->check->columns->aggregate($at, TextColumn::computed('value', fn (): string => ''), $column);

            return;
        }
        $holder = $column instanceof RelatedColumn ? $this->check->columns->related($at, $column) : $column->holder();
        if ($holder !== null) {
            $this->check->columns->column($at, $holder, $column->name(), ValueKind::cases());
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->check->problems[] = "{$at} would tell what ".$holder::class.' hides.';
            }
        }
    }
}
