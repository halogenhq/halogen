<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Table\Group;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** Names its terms by the translated column. */
final class SummarizedTermResource extends TermResource
{
    public function slug(): string
    {
        return 'terms';
    }

    public function recordTitle(Columns $term): Column
    {
        return $term->summary;
    }

    public function form(Columns $term): Form
    {
        return Form::make([
            TextInput::make($term->name)->required(),
            Textarea::make($term->summary)->translatable(),
            Select::relationship($term->main->summary), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
        ]);
    }

    public function table(Columns $term): Table
    {
        return Table::make([TextColumn::make($term->name)])
            ->filters([SelectFilter::relationship($term->main->summary)]) // @phpstan-ignore argument.type (the fixture casts the translations to an array)
            ->groups([Group::relationship($term->main->summary)]); // @phpstan-ignore argument.type (the fixture casts the translations to an array)
    }

    public function infolist(Columns $term): ?Infolist
    {
        return null;
    }

    public function globalSearch(Columns $term): GlobalSearch
    {
        return GlobalSearch::make([$term->name, $term->summary]);
    }

    public function relationManagers(): array
    {
        return [TermVariants::class];
    }
}
