<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\UntranslatedFilter;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Term> */
class TermResource extends Resource
{
    protected string $model = Term::class;

    public function recordTitle(Columns $term): Column
    {
        return $term->name;
    }

    public function form(Columns $term): Form
    {
        return Form::make([
            TextInput::make($term->name)->required(),
            Textarea::make($term->summary)->translatable()->required()->maxLength(20),
            Toggle::make($term->is_featured)->visibleWhen(field($term->summary)->filled()),
        ]);
    }

    public function table(Columns $term): Table
    {
        return Table::make([
            TextColumn::make($term->name),
            TextColumn::make($term->summary)->translatable()->sortable()->searchable(),
        ])->filters([UntranslatedFilter::make($term->summary)])->recordActions([ReplicateAction::make()]);
    }

    public function infolist(Columns $term): ?Infolist
    {
        return Infolist::make([TextEntry::make($term->summary)->translatable()]);
    }

    public function export(Columns $term): Exporter
    {
        return Exporter::make();
    }

    public function import(Columns $term): Importer
    {
        return Importer::make([
            ImportColumn::make($term->name)->requiredMapping(),
            ImportColumn::make($term->summary)->requiredMapping()->example('A mark')->guess('Text'),
        ])->resolveRecord($term->name);
    }
}
