<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Export\Csv;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Resource;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Str;
use OpenSpout\Writer\XLSX\Writer;

/** @internal */
final class ExporterMakeCommand extends TransferMakeCommand
{
    protected $signature = 'make:halogen-exporter
    {model : The model whose resource exports its list, such as Post}
    {--generate : Add the columns of the model\'s table that the list doesn\'t show}
    {--xlsx : Offer an Excel workbook too}
    {--panel=admin : The ID of the panel whose resource it is}
    {--f|force : Replace the resource\'s export() if it has one}';

    protected $description = 'Let a resource export its list to a file';

    protected function transfer(): string
    {
        return 'export';
    }

    protected function body(Resource $resource, Model $model, string $variable): array
    {
        $columns = $this->option('generate') ? $this->unlisted($resource, $model) : [];
        $lines = implode('', array_map(fn (string $column): string => "\n            ExportColumn::make(\${$variable}->{$column}),", $columns));
        $formats = $this->option('xlsx') ? '->formats(new Csv, new Xlsx)' : '';
        if ($this->option('xlsx') && ! class_exists(Writer::class)) {
            $this->components->warn('A workbook needs OpenSpout: run composer require openspout/openspout.');
        }

        return [
            "    public function export(Columns \${$variable}): Exporter\n    {\n        return Exporter::make(".($lines === '' ? '' : "[{$lines}\n        ]")."){$formats};\n    }",
            [Exporter::class, ...($columns === [] ? [] : [ExportColumn::class]), ...($formats === '' ? [] : [Csv::class, Xlsx::class])],
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    private function unlisted(Resource $resource, Model $model): array
    {
        $shown = array_map(fn (Column $column): string => $column->name(), $resource->resolveTable()->columns);
        $keys = [];
        foreach ($resource->resolveTable()->columns as $column) {
            $relation = Str::before($column->name(), '__');
            $related = $relation !== $column->name() && method_exists($model, $relation) ? $model->{$relation}() : null;
            if ($related instanceof BelongsTo) {
                $keys[] = $related->getForeignKeyName();
            }
        }
        $casts = $model->getCasts();

        return array_values(array_filter(
            $model->getConnection()->getSchemaBuilder()->getColumnListing($model->getTable()),
            fn (string $column): bool => ! in_array($column, [...$shown, ...$keys, ...$model->getHidden()], true) && ! str_starts_with($casts[$column] ?? '', 'encrypted') && ($casts[$column] ?? null) !== 'hashed',
        ));
    }
}
