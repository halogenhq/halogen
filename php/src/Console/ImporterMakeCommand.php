<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;

/** @internal */
final class ImporterMakeCommand extends TransferMakeCommand
{
    protected $signature = 'make:halogen-importer
    {model : The model whose resource imports records, such as Post}
    {--panel=admin : The ID of the panel whose resource it is}
    {--f|force : Replace the resource\'s import() if it has one}';

    protected $description = 'Let a resource import records from a file';

    protected function transfer(): string
    {
        return 'import';
    }

    protected function body(Resource $resource, Model $model, string $variable): array
    {
        $lines = [];
        foreach ($resource->resolveForm()->fields as $field) {
            $column = $this->column($field, $variable);
            if ($column !== null) {
                $lines[] = "            {$column}".($field->isRequired ? '->requiredMapping()' : '').',';
            }
        }
        if ($lines === []) {
            $this->components->error("The form writes nothing that a file's cell holds, and an import writes through the form.");

            return [null, []];
        }

        return [
            "    public function import(Columns \${$variable}): Importer\n    {\n        return Importer::make([\n".implode("\n", $lines)."\n        ]);\n    }",
            [ImportColumn::class, Importer::class],
        ];
    }

    protected function hint(Model $model): void
    {
        parent::hint($model);
        if (! Schema::hasTable('halogen_import_rows')) {
            $this->components->bulletList(['Run php artisan vendor:publish --tag=halogen-migrations and migrate: an import keeps what came of each row.']);
        }
    }

    private function column(Field $field, string $variable): ?string
    {
        if ($field->isInput() || $field->related !== null || $field->isWriteOnly() || $field instanceof FileUpload || $field instanceof Hidden || ! $field->writesOn(Operation::Create)) {
            return null;
        }
        $column = $field->column;
        if (! $column instanceof RelatedColumn) {
            return "ImportColumn::make(\${$variable}->{$column->name()})";
        }

        return $field instanceof ChoosesRecords && $field->relatedRecords() !== null && $field->link() === null
            ? "ImportColumn::relationship(\${$variable}->{$column->relation()}->{$column->name()})"
            : null;
    }
}
