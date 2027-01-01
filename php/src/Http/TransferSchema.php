<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Export\Format;
use Halogen\Export\Sheets;
use Halogen\Imports\Imports;
use Halogen\Imports\OfferedColumn;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Exporter;
use Halogen\Schema\Importer;
use Halogen\Schema\Map;

/**
 * What the dialogs of a list's export and import offer the user. Nothing where they may not run one.
 *
 * @internal
 */
final readonly class TransferSchema
{
    public function __construct(private ResourceAccess $access, private ActionSchema $actions, private Sheets $sheets, private Imports $imports) {}

    /** @param \Halogen\Resource<*> $resource */
    public function exporter(Resource $resource): Exporter|Absent
    {
        $exporter = $resource->resolveExporter();
        if ($exporter === null || $this->access->exports($resource)->denied()) {
            return Absent::Property;
        }
        $labels = array_filter(array_combine(self::ids($exporter->formats), array_map(fn (Format $format): ?string => $format->label(), $exporter->formats)), is_string(...));

        return new Exporter(
            $this->sheets->of($resource, $exporter)->toSchema(),
            self::ids($exporter->formats),
            formatLabels: $labels === [] ? Absent::Property : new Map($labels),
            options: $this->actions->options($resource, $exporter->options),
            optionLabels: $this->actions->optionLabels($resource, $exporter->options),
        );
    }

    /** @param \Halogen\Resource<*> $resource */
    public function importer(Resource $resource): Importer|Absent
    {
        $importer = $resource->resolveImporter();
        if ($importer === null || $this->access->imports($resource, $importer)->denied()) {
            return Absent::Property;
        }

        return new Importer(
            array_map(fn (OfferedColumn $column) => $column->toSchema(), $this->imports->columns($resource, $importer)),
            $importer->maxRows,
            headerOffset: $importer->headerOffset ?: Absent::Property,
            csvEncoding: $importer->csvEncoding ?? Absent::Property,
            options: $this->actions->options($resource, $importer->options),
            optionLabels: $this->actions->optionLabels($resource, $importer->options),
        );
    }

    /**
     * @param  list<Format>  $formats
     * @return list<string>
     */
    private static function ids(array $formats): array
    {
        return array_map(fn (Format $format): string => $format->id(), $formats);
    }
}
