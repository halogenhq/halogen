<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Action\CreateAction;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\FileUpload;
use Halogen\RelatedValues\ImportsValue;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;

/**
 * The columns of an import, and how it finds its records.
 *
 * @internal
 */
final readonly class ImporterProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param Resource<*> $resource */
    public function importer(string $at, Resource $resource, Importer $importer): void
    {
        $names = [];
        foreach ($importer->columns as $column) {
            $source = $column->column;
            $name = $source instanceof RelatedColumn ? "{$source->relation()}.{$source->name()}" : $source->name();
            if ($source->model() !== $resource->model()) {
                $this->check->problems[] = "{$at}: [{$name}] names a column of {$source->model()}, but the resource's model is {$resource->model()}.";

                continue;
            }
            if ($source instanceof RelatedColumn && Imports::name($column) === null) {
                $this->check->problems[] = $column->isSeveral
                    ? "{$at}: [{$name}] relates through {$source->relation()}(), and ImportColumn::belongsToMany() takes a BelongsToMany."
                    : "{$at}: [{$name}] relates through {$source->relation()}(), and ImportColumn::relationship() takes a BelongsTo. A BelongsToMany has ImportColumn::belongsToMany().";

                continue;
            }
            $names[] = (string) Imports::name($column);
            $field = Imports::field($resource, $column);
            if ($field === null) {
                $this->check->problems[] = "{$at}: [{$name}] is no field that the form writes, which an import writes through.";
            } elseif ($field instanceof FileUpload) {
                $this->check->problems[] = "{$at}: [{$name}] is a field of files, which no cell holds.";
            } elseif ($field->related !== null && ! $field->related instanceof ImportsValue) {
                $this->check->problems[] = "{$at}: [{$name}] keeps its value in a table of its own, and ".$field->related::class.' reads none from a cell: implement ImportsValue.';
            } elseif ($column->isSeveral && ! ($field instanceof ChoosesRecords && $field->link() !== null)) {
                $this->check->problems[] = "{$at}: [{$name}] links records by their titles, and the form's field links none. Make it a Select::belongsToMany().";
            } elseif ($source instanceof RelatedColumn && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null)) {
                $this->check->problems[] = "{$at}: [{$name}] finds a record by its title, and the form's field offers none. Make it a Select::relationship().";
            }
            if ($column->fallback !== null && ! $source instanceof RelatedColumn) {
                $this->check->problems[] = "{$at}: [{$name}] has a fallback(), which only a relationship's column takes.";
            }
        }
        foreach (DeclarationCheck::twice($names) as $name) {
            $this->check->problems[] = "{$at}: two columns are [{$name}].";
        }
        if ($names === []) {
            $this->check->problems[] = "{$at} has no columns.";
        }
        $encoding = $importer->csvEncoding;
        if ($encoding !== null && ! CsvEncoding::isKnown($encoding)) {
            $this->check->problems[] = "{$at}: csvEncoding() takes a legacy encoding of the WHATWG Encoding Standard by its name, such as `windows-1250` or `shift_jis`, and not [{$encoding}].";
        } elseif ($encoding !== null && (! extension_loaded('iconv') || CsvEncoding::decode($encoding, 'a') === null)) {
            $this->check->problems[] = "{$at}: this PHP's iconv can't read [{$encoding}], which csvEncoding() names.";
        }
        $resolve = $importer->resolve?->name();
        if ($resolve !== null && ! in_array($resolve, $names, true)) {
            $this->check->problems[] = "{$at}: resolveRecord() finds records by [{$resolve}], which the import has no column of.";
        }
        if ($importer->resolve?->isInput === true) {
            $this->check->problems[] = "{$at}: resolveRecord() finds records by [{$resolve}], which is no column of theirs.";
        }
        if ($resolve === null && $importer->isUpdateOnly) {
            $this->check->problems[] = "{$at}: updateOnly() needs resolveRecord(), which finds the records.";
        }
        if ($resource instanceof ManagedResource && ! $importer->isUpdateOnly && ! array_any($resource->indexHeaderActions(), fn (mixed $action): bool => $action instanceof CreateAction)) {
            $this->check->problems[] = "{$at} creates records, which this manager doesn't offer: add CreateAction to headerActions(), or updateOnly().";
        }
    }
}
