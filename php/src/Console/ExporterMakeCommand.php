<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Resource;
use Halogen\Support\OpenSpout;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class ExporterMakeCommand extends TransferMakeCommand
{
    protected $signature = 'make:halogen-exporter
    {model : The model whose resource exports its list, such as Post}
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
        $formats = $this->option('xlsx') ? '->formats(new Csv, new Xlsx)' : '';
        $problem = app(OpenSpout::class)->problem();
        if ($this->option('xlsx') && $problem !== null) {
            $this->components->warn(ucfirst($problem));
        }

        return [
            "    public function export(Columns \${$variable}): Exporter\n    {\n        return Exporter::make(){$formats};\n    }",
            [Exporter::class, ...($formats === '' ? [] : [Csv::class, Xlsx::class])],
        ];
    }
}
