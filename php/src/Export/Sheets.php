<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Http\ListTables;
use Halogen\I18n\Translations;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\SparklineColumn;

/** @internal */
final readonly class Sheets
{
    public function __construct(private ListTables $tables) {}

    /**
     * What the user may have in a file: the columns of the list that they see, but its images, and the export's own.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public function of(Resource $resource, Exporter $exporter): Sheet
    {
        $own = [];
        foreach ($exporter->columns as $column) {
            $own[$column->name()] = $column;
        }
        $columns = [];
        foreach ($this->tables->of($resource)->columns as $column) {
            if (! $column instanceof ImageColumn && ! $column instanceof SparklineColumn) {
                $columns[] = new SheetColumn($column, $own[$column->name()] ?? null, $exporter->selectsColumns && ! $column->isToggledHidden);
                unset($own[$column->name()]);
            }
        }
        $added = array_diff_key($own, array_flip($this->tables->withheld($resource)));

        $columns = [...$columns, ...array_values(array_map(fn (ExportColumn $column): SheetColumn => new SheetColumn(null, $column, $exporter->selectsColumns), $added))];

        return new Sheet(array_merge([], ...array_map(fn (SheetColumn $column): array => $column->inLocales(Translations::current()), $columns)));
    }
}
